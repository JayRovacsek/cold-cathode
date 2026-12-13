{
  autoPatchelfHook,
  coreutils,
  dockerTools,
  fetchFromGitHub,
  gawk,
  gcc-unwrapped,
  gnugrep,
  gnused,
  jq,
  lib,
  makeWrapper,
  python3,
  rocmPackages,
  stdenv,
}:
let
  image = dockerTools.pullImage {
    imageName = "ghcr.io/peonist-ai/halogen-flash-server";
    imageDigest = "sha256:ef5f63e9622be3e2a2c710173af2d6915ee7d8e6a466f5ded8e73fbaffcb430f";
    outputHash = "sha256-O6DTCwUOpRJZUAVU3IZzo1iNlofWDAq2EAqFa15khXE=";
    outputHashAlgo = "sha256";
    finalImageName = "halogen-flash-server";
    finalImageTag = "0.22.3";
  };

  python3Env = python3.withPackages (
    ps: with ps; [
      fastapi
      huggingface-hub
      jinja2
      numpy
      pydantic
      starlette
      transformers
      uvicorn
    ]
  );
in
stdenv.mkDerivation {
  pname = "halogen-flash-server";
  version = "0.22.3";

  src = fetchFromGitHub {
    owner = "peonist-ai";
    repo = "halogen-flash-server";
    rev = "v0.22.3";
    hash = "sha256-WwjgBcaZA4A8C70u2boFDQa2eyHTYPE1rcJ7ieoS0xU=";
  };

  buildInputs = [
    rocmPackages.clr
    rocmPackages.hipblaslt
    gcc-unwrapped.lib
  ];

  nativeBuildInputs = [
    autoPatchelfHook
    jq.dev
    makeWrapper
  ];

  # The 0.22.x image bundles its own XRT under /opt/xilinx/xrt, but the
  # nixpkgs pin this flake uses (3ec6363…, 2026-10) has no `xrt-amdxdna`
  # package (nor a plain `xrt` attribute), so this package does not vendor
  # it — halogen-npu's libxrt_coreutil.so.2 stays tolerated as missing and
  # NPU mode still relies on the host providing XRT on the loader path.
  # Vendoring options (extract the image's /opt/xilinx/xrt, or bump the
  # nixpkgs pin) are recorded as follow-ups in the full-plan decision log.
  autoPatchelfIgnoreMissingDeps = "libxrt_coreutil.so.2";

  dontConfigure = true;
  dontStrip = true;

  buildPhase = ''
    runHook preBuild

    mkdir -p archive rootfs
    tar -xf ${image} -C archive

    for layer in $(jq -r '.[0].Layers[]' archive/manifest.json); do
      mkdir -p layer
      tar -xf "archive/$layer" -C layer
      # Whiteout files are mode 0000; make the tree readable so the
      # layer can be copied once its markers have been applied.
      chmod -R u+rX layer

      # Opaque directories replace everything the previous layers put
      # in them; then named whiteouts remove their targets.
      for opq in $(find layer -name '.wh..wh..opq'); do
        rel="''${opq#layer/}"
        if [ -d "rootfs/''${rel%/*}" ]; then
          find "rootfs/''${rel%/*}" -mindepth 1 ! -name '.wh.*' -delete
        fi
      done
      for wh in $(find layer -name '.wh.*' ! -name '.wh..wh..opq'); do
        rel="''${wh#layer/}"
        base="''${rel##*/}"
        rm -rf "rootfs/''${rel%/*}/''${base#.wh.}"
      done

      # Drop the markers, then merge the layer's real files in.
      find layer -name '.wh.*' -delete
      cp -a layer/. rootfs/
      rm -rf layer
    done

    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall

    mkdir -p $out/bin $out/libexec $out/opt/halogen/npu $out/share/halogen

    # Engine binaries, vendored from the upstream image. The image is
    # multi-engine (HALOGEN_IMAGE_ENGINES=flash_next qwen4a3, set in the
    # launcher below), so the qwen4a3 engine's own binaries are vendored
    # too: the entrypoint's engine_for_checkpoint picks
    # flash_serve-$geom / halogen-tools-$geom from the checkpoint's HGN1
    # header, and the sed below rewrites the /usr/local/bin prefix while
    # leaving the -qwen4a3 suffix intact.
    cp rootfs/usr/local/bin/flash_serve $out/bin/flash_serve
    cp rootfs/usr/local/bin/halogen-tools $out/bin/halogen-tools
    cp rootfs/usr/local/bin/flash_serve-qwen4a3 $out/bin/flash_serve-qwen4a3
    cp rootfs/usr/local/bin/halogen-tools-qwen4a3 $out/bin/halogen-tools-qwen4a3
    cp rootfs/usr/local/bin/halogen-npu $out/bin/halogen-npu
    cp rootfs/usr/local/bin/halogen-healthcheck $out/bin/halogen-healthcheck
    chmod +w $out/bin/*

    # Tuning plan, draft vocab and NPU model pins.
    cp rootfs/opt/halogen/flash-tune.plan $out/opt/halogen/flash-tune.plan
    cp rootfs/opt/halogen/draft-vocab.lists $out/opt/halogen/draft-vocab.lists
    cp rootfs/opt/halogen/npu/models.txt $out/opt/halogen/npu/models.txt

    # Serving front-end and tooling (Python).
    cp -r rootfs/halogen/tools $out/share/halogen/tools

    # The repo's entrypoint with its hardcoded image paths rewritten to
    # this output.
    # Double quotes so the shell expands $out to this output path; single
    # quotes left the literal text `$out` in the script, which trips
    # `set -u` wherever the entrypoint references it outside a function
    # that defines a local `out`.
    sed \
      -e "s|/usr/local/bin/flash_serve|$out/bin/flash_serve|g" \
      -e "s|/usr/local/bin/halogen-tools|$out/bin/halogen-tools|g" \
      -e "s|/usr/local/bin/halogen-npu|$out/bin/halogen-npu|g" \
      -e "s|/usr/local/bin/halogen-healthcheck|$out/bin/halogen-healthcheck|g" \
      -e "s|/opt/halogen|$out/opt/halogen|g" \
      -e "s|/halogen/tools|$out/share/halogen/tools|g" \
      -e "s|python3|${python3Env}/bin/python3|g" \
      $src/deploy/entrypoint.sh > $out/libexec/halogen-entrypoint.sh
    chmod +x $out/libexec/halogen-entrypoint.sh

    # Launcher: entrypoint plus the image-borne ENV defaults (each still
    # overridable from the environment).
    # The entrypoint calls awk/grep/sed and coreutils (stat, du, seq,
    # env, timeout, ...) unqualified, and some hub helpers call `hf` bare
    # instead of via $_hg_hf; in the image the Debian base tree provided
    # them, but this package installs only the halogen payload. NixOS
    # gives every service a minimal default PATH (coreutils, findutils,
    # gnugrep, gnused, systemd) which has no awk, so prepend the nixpkgs
    # equivalents (decision log 2026-12-14: adopted from the nix-config
    # 0.22.3 derivation; its CORS-injection patch is NOT adopted — this
    # package mirrors upstream behaviour).
    makeWrapper $out/libexec/halogen-entrypoint.sh \
      $out/bin/halogen-flash-server \
      --prefix PATH : "${lib.getBin coreutils}/bin:${lib.getBin gawk}/bin:${lib.getBin gnugrep}/bin:${lib.getBin gnused}/bin:${python3Env}/bin" \
      --run 'export HALOGEN_ARCH="''${HALOGEN_ARCH:-gfx1151}"' \
      --run 'export HIP_FORCE_DEV_KERNARG="''${HIP_FORCE_DEV_KERNARG:-1}"' \
      --run 'export HALOGEN_ATTN_FA="''${HALOGEN_ATTN_FA:-64}"' \
      --run 'export HALOGEN_PROMPT_CACHE="''${HALOGEN_PROMPT_CACHE:-2}"' \
      --run 'export HALOGEN_PREFILL_CHUNK="''${HALOGEN_PREFILL_CHUNK:-32768}"' \
      --run 'export HALOGEN_KV_SLOTS="''${HALOGEN_KV_SLOTS:-4}"' \
      --run 'export HALOGEN_CTX="''${HALOGEN_CTX:-262144}"' \
      --run 'export HALOGEN_MAX_TOK="''${HALOGEN_MAX_TOK:-32768}"' \
      --run 'export HALOGEN_MATMUL_ALGOS="''${HALOGEN_MATMUL_ALGOS:-1}"' \
      --run 'export HALOGEN_MATMUL_BUCKET="''${HALOGEN_MATMUL_BUCKET:-1}"' \
      --run 'export HALOGEN_MATMUL_TUNING_FILE="''${HALOGEN_MATMUL_TUNING_FILE:-/1rz4g4znpzjwh1xymhjpm42vipw92pr73vdgl6xs1hycac8kf2n9/opt/halogen/flash-tune.plan}"' \
      --run 'export HALOGEN_DRAFT_VOCAB_FILE="''${HALOGEN_DRAFT_VOCAB_FILE:-/1rz4g4znpzjwh1xymhjpm42vipw92pr73vdgl6xs1hycac8kf2n9/opt/halogen/draft-vocab.lists}"' \
      --run 'export _hg_hf="''${_hg_hf:-${python3Env}/bin/hf}"' \
      --run 'export HALOGEN_TOKENIZER="''${HALOGEN_TOKENIZER:-/tokenizer}"' \
      --run 'export HALOGEN_PORT="''${HALOGEN_PORT:-8730}"' \
      --run 'export HALOGEN_BIND="''${HALOGEN_BIND:-127.0.0.1}"' \
      --run 'export HALOGEN_API_PORT="''${HALOGEN_API_PORT:-8731}"' \
      --run 'export HALOGEN_MAX_TOKENS_CAP="''${HALOGEN_MAX_TOKENS_CAP:-65536}"' \
      --run 'export HALOGEN_QUEUE_TIMEOUT="''${HALOGEN_QUEUE_TIMEOUT:-3600}"' \
      --run 'export HALOGEN_IMAGE_VERSION="0.22.3"' \
      --run 'export HALOGEN_IMAGE_ENGINES="''${HALOGEN_IMAGE_ENGINES:-flash_next qwen4a3}"' \
      --run 'export HALOGEN_IMAGE_MODES="''${HALOGEN_IMAGE_MODES:-all engine api bench sweep convert inspect verify ppl niah}"' \
      --run 'export PYTHONUNBUFFERED="''${PYTHONUNBUFFERED:-1}"' \
      --run 'export HF_HUB_OFFLINE="''${HF_HUB_OFFLINE:-1}"' \
      --run 'export TRANSFORMERS_VERBOSITY="''${TRANSFORMERS_VERBOSITY:-error}"'

    patchShebangs $out/libexec $out/bin

    # The EULA requires its licence texts to travel with the software.
    mkdir -p $out/share/licenses/halogen-flash-server
    cp $src/LICENSE.md $out/share/licenses/halogen-flash-server/LICENSE.md
    cp $src/THIRD-PARTY-NOTICES.md \
      $out/share/licenses/halogen-flash-server/THIRD-PARTY-NOTICES.md

    runHook postInstall
  '';

  meta = {
    mainProgram = "halogen-flash-server";
    license = lib.licenses.unfreeRedistributable;
  };
}
