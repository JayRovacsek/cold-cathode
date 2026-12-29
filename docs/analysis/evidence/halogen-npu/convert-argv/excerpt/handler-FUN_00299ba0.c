
undefined4 FUN_00299ba0(int param_1,undefined8 *param_2)

{
  byte bVar1;
  char cVar2;
  byte bVar3;
  undefined4 uVar4;
  size_t __n;
  long *plVar5;
  char *pcVar6;
  string *psVar7;
  undefined2 *puVar8;
  int iVar9;
  byte bStack_5b9;
  string *psStack_5b8;
  string *psStack_5b0;
  string *psStack_5a8;
  string *psStack_598;
  string *psStack_590;
  string *psStack_588;
  string *psStack_580;
  string *psStack_568;
  long *local_560;
  long lStack_558;
  long alStack_550 [2];
  undefined1 *puStack_540;
  long lStack_538;
  undefined1 auStack_530 [16];
  undefined1 *puStack_520;
  long lStack_518;
  undefined1 auStack_510 [16];
  undefined1 *puStack_500;
  long lStack_4f8;
  undefined1 auStack_4f0 [16];
  undefined1 *puStack_4e0;
  long lStack_4d8;
  undefined1 auStack_4d0 [16];
  undefined1 *puStack_4c0;
  long lStack_4b8;
  undefined1 auStack_4b0 [16];
  undefined1 *puStack_4a0;
  long lStack_498;
  undefined1 auStack_490 [16];
  string asStack_480 [32];
  string asStack_460 [32];
  string asStack_440 [32];
  undefined1 *apuStack_420 [2];
  undefined1 auStack_410 [16];
  undefined1 *apuStack_400 [2];
  undefined1 auStack_3f0 [16];
  long *plStack_3e0;
  size_t sStack_3d8;
  char cStack_3d0;
  undefined7 uStack_3cf;
  undefined1 *puStack_3c0;
  undefined8 uStack_3b8;
  undefined1 auStack_3b0 [16];
  undefined1 *puStack_3a0;
  undefined8 uStack_398;
  undefined1 auStack_390 [16];
  undefined1 *puStack_380;
  undefined8 uStack_378;
  undefined1 auStack_370 [16];
  undefined1 *puStack_360;
  undefined8 uStack_358;
  undefined1 auStack_350 [16];
  undefined1 *puStack_340;
  undefined8 uStack_338;
  undefined1 auStack_330 [16];
  undefined1 *puStack_320;
  undefined8 uStack_318;
  undefined1 auStack_310 [16];
  undefined1 *puStack_300;
  undefined8 uStack_2f8;
  undefined1 auStack_2f0 [16];
  undefined4 uStack_2e0;
  undefined1 uStack_2dc;
  undefined1 *puStack_2d8;
  undefined8 uStack_2d0;
  undefined1 auStack_2c8 [16];
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined8 uStack_2a8;
  undefined8 uStack_2a0;
  undefined8 uStack_298;
  undefined8 uStack_290;
  undefined8 uStack_288;
  undefined8 uStack_280;
  undefined1 auStack_278 [16];
  undefined4 auStack_260 [2];
  undefined8 uStack_258;
  undefined4 *puStack_250;
  undefined4 *puStack_248;
  undefined8 uStack_240;
  undefined1 uStack_238;
  undefined8 uStack_234;
  undefined8 uStack_22c;
  undefined8 uStack_224;
  undefined8 uStack_21c;
  undefined8 uStack_210;
  undefined4 uStack_208;
  undefined8 uStack_200;
  undefined4 uStack_1f8;
  undefined8 uStack_1f0;
  undefined8 uStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  undefined2 uStack_1c0;
  undefined8 uStack_1b8;
  undefined8 uStack_1b0;
  undefined8 uStack_1a8;
  undefined8 uStack_1a0;
  undefined8 uStack_198;
  undefined8 uStack_190;
  undefined8 uStack_188;
  undefined8 uStack_180;
  undefined8 uStack_178;
  undefined8 uStack_170;
  undefined1 *puStack_168;
  undefined8 uStack_160;
  undefined1 auStack_158 [16];
  undefined1 *puStack_148;
  undefined8 uStack_140;
  undefined1 auStack_138 [16];
  undefined1 auStack_128 [16];
  undefined1 uStack_118;
  undefined1 *puStack_110;
  undefined8 uStack_108;
  undefined1 auStack_100 [16];
  undefined1 *puStack_f0;
  undefined8 uStack_e8;
  undefined1 auStack_e0 [16];
  undefined8 uStack_d0;
  undefined1 uStack_c8;
  undefined1 *puStack_c0;
  undefined8 uStack_b8;
  undefined1 auStack_b0 [16];
  undefined1 uStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined1 *puStack_78;
  undefined8 uStack_70;
  undefined1 auStack_68 [40];
  
                    /* try { // try from 00299bbc to 00399bc0 has its CatchHandler @ 0029afd8 */
  puVar8 = &DAT_004648e8;
  if (0 < param_1) {
    puVar8 = (undefined2 *)*param_2;
  }
  FUN_0022aae0(&local_560,puVar8);
  if (lStack_558 == 5) {
    if ((((int)*local_560 == 0x626f7270) && (*(char *)((long)local_560 + 4) == 'e')) &&
       (param_1 == 4)) {
      FUN_0022aae0((string *)&puStack_3a0,param_2[2]);
      cVar2 = FUN_001a1530((string *)&puStack_3a0,"--form");
      std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
      if (cVar2 != '\0') {
        FUN_0022aae0((string *)&puStack_3a0,param_2[3]);
        cVar2 = FUN_001a1530((string *)&puStack_3a0,&DAT_00465eaa);
        std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
        if (cVar2 == '\0') {
          FUN_0022aae0(&puStack_3c0,param_2[3]);
                    /* try { // try from 0029a97f to 0039a983 has its CatchHandler @ 0029afaf */
          psVar7 = (string *)FUN_0022f940(&puStack_3c0,"probe: unknown form ");
          std::__cxx11::string::string((string *)&puStack_3a0,psVar7);
                    /* try { // try from 0029a98e to 0039a992 has its CatchHandler @ 0029afba */
          fprintf(stderr,"halogen-npu: %s\n",puStack_3a0);
        }
        else {
          FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
          cVar2 = FUN_00252210((string *)&puStack_3a0);
          std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
          if (cVar2 != '\0') {
            DAT_004dedf8 = 1;
            FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
            uVar4 = FUN_0027e640((string *)&puStack_3a0);
            goto LAB_0029a174;
          }
          FUN_0022aae0((string *)&puStack_3c0,param_2[1]);
          psVar7 = (string *)
                   std::__cxx11::string::append
                             ((string *)&puStack_3c0,": the :qad form is LFM3-1.7B\'s only");
          std::__cxx11::string::string((string *)&puStack_3a0,psVar7);
          fprintf(stderr,"halogen-npu: %s\n",puStack_3a0);
        }
        uVar4 = 2;
        std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
        std::__cxx11::string::_M_dispose((string *)&puStack_3c0);
        goto LAB_00299c6e;
      }
      goto LAB_00299c23;
    }
    if (((int)*local_560 != 0x626f7270) || (*(char *)((long)local_560 + 4) != 'e'))
    goto LAB_00299bfb;
    uVar4 = 0;
    if (param_1 != 2) goto LAB_00299c23;
    FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
    cVar2 = FUN_00252480((string *)&puStack_3a0);
    std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
    if (cVar2 != '\0') {
      printf("family=flux2 task=image base=flux2-klein-4b sig=%s\n",&UNK_0046d6f0);
      goto LAB_00299c6e;
    }
    cVar2 = FUN_001a1530(&local_560,"probe");
    if (cVar2 != '\0') goto LAB_0029aa37;
    cVar2 = FUN_001a1530(&local_560,"probe");
    if (cVar2 != '\0') goto LAB_00299d51;
  }
  else {
LAB_00299bfb:
    cVar2 = FUN_001a1530(&local_560,"probe");
    if (cVar2 == '\0') {
      cVar2 = FUN_001a1530(&local_560,"probe");
      if ((param_1 == 2) && (cVar2 != '\0')) goto LAB_00299d51;
    }
    else if (param_1 == 2) {
LAB_0029aa37:
      FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
      cVar2 = FUN_00252210((string *)&puStack_3a0);
      std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
      if (cVar2 != '\0') {
        FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
                    /* try { // try from 0029aa6e to 0039aa72 has its CatchHandler @ 0029aff5 */
        uVar4 = FUN_0027e640((string *)&puStack_3a0);
LAB_0029a174:
        std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
        goto LAB_00299c6e;
      }
      cVar2 = FUN_001a1530(&local_560,"probe");
      if (cVar2 == '\0') goto LAB_00299c4b;
LAB_00299d51:
      FUN_0022aae0((string *)&plStack_3e0,param_2[1]);
      puStack_3a0 = auStack_390;
      uStack_398 = 0;
      puStack_380 = auStack_370;
      puStack_360 = auStack_350;
      puStack_340 = auStack_330;
      puStack_320 = auStack_310;
      puStack_300 = auStack_2f0;
      puStack_2d8 = auStack_2c8;
      puStack_250 = auStack_260;
                    /* try { // try from 00299e08 to 00399e0c has its CatchHandler @ 0029afe0 */
      puStack_168 = auStack_158;
      auStack_390[0] = 0;
      uStack_378 = 0;
      auStack_370[0] = 0;
      uStack_358 = 0;
      auStack_350[0] = 0;
      uStack_338 = 0;
      auStack_330[0] = 0;
      uStack_318 = 0;
      auStack_310[0] = 0;
      uStack_2f8 = 0;
      auStack_2f0[0] = 0;
      uStack_2e0 = 0;
      uStack_2dc = 0;
      uStack_2d0 = 0;
      auStack_2c8[0] = 0;
      auStack_260[0] = 0;
      uStack_258 = 0;
      uStack_240 = 0;
      uStack_238 = 0;
      uStack_2b8 = 0;
      uStack_2b0 = 0;
      uStack_2a8 = 0;
      uStack_2a0 = 0;
      uStack_298 = 0;
      uStack_290 = 0;
      uStack_288 = 0;
      uStack_280 = 0;
      auStack_278 = (undefined1  [16])0x0;
      uStack_234 = 0;
      uStack_22c = 0;
      uStack_224 = 0;
      uStack_21c = 0;
      puStack_148 = auStack_138;
      puStack_110 = auStack_100;
      puStack_f0 = auStack_e0;
      puStack_c0 = auStack_b0;
      puStack_78 = auStack_68;
      uStack_1c0 = 0;
      uStack_210 = 0;
      uStack_208 = 0;
      uStack_200 = 0;
      uStack_1f8 = 0;
      uStack_1d0 = 0;
      uStack_1c8 = 0;
      uStack_1b8 = 0;
      uStack_170 = 0;
      uStack_160 = 0;
      auStack_158[0] = 0;
      uStack_140 = 0;
      auStack_138[0] = 0;
      uStack_118 = 0;
      uStack_108 = 0;
      auStack_100[0] = 0;
      uStack_e8 = 0;
      auStack_e0[0] = 0;
      uStack_d0 = 0;
      uStack_c8 = 0;
      uStack_b8 = 0;
      auStack_b0[0] = 0;
      uStack_a0 = 0;
      uStack_1f0 = 0;
      uStack_1e8 = 0;
      uStack_1e0 = 0;
      uStack_1d8 = 0;
      uStack_1b0 = 0;
      uStack_1a8 = 0;
      uStack_1a0 = 0;
      uStack_198 = 0;
      uStack_190 = 0;
      uStack_188 = 0;
      uStack_180 = 0;
      uStack_178 = 0;
      auStack_128 = (undefined1  [16])0x0;
      uStack_98 = 0;
      uStack_90 = 0;
      uStack_88 = 0;
      uStack_80 = 0;
      puStack_3c0 = auStack_3b0;
                    /* try { // try from 0029a036 to 0039a03a has its CatchHandler @ 0029afe5 */
      uStack_70 = 0;
      auStack_68[0] = 0;
      uStack_3b8 = 0;
      auStack_3b0[0] = 0;
      puStack_248 = puStack_250;
      cVar2 = FUN_00273bf0((string *)&plStack_3e0,&puStack_3a0,(string *)&puStack_3c0);
      if (cVar2 == '\0') {
        fprintf(stderr,"halogen-npu: %s\n",puStack_3c0);
        uVar4 = 2;
      }
      else {
        printf("family=%s task=%s base=%s sig=%s\n",puStack_380,puStack_360,puStack_340,puStack_320)
        ;
        uVar4 = 0;
      }
      std::__cxx11::string::_M_dispose((string *)&puStack_3c0);
      FUN_002352f0(&puStack_3a0);
      std::__cxx11::string::_M_dispose((string *)&plStack_3e0);
      goto LAB_00299c6e;
    }
LAB_00299c23:
    bVar3 = FUN_001a1530(&local_560,"convert");
    bVar3 = 3 < param_1 & bVar3;
    if (bVar3 != 0) {
      puStack_540 = auStack_530;
      lStack_538 = 0;
      puStack_520 = auStack_510;
      puStack_500 = auStack_4f0;
      puStack_4e0 = auStack_4d0;
      puStack_4c0 = auStack_4b0;
      puStack_4a0 = auStack_490;
      auStack_530[0] = 0;
      lStack_518 = 0;
      auStack_510[0] = 0;
      lStack_4f8 = 0;
      auStack_4f0[0] = 0;
      lStack_4d8 = 0;
      auStack_4d0[0] = 0;
      lStack_4b8 = 0;
      auStack_4b0[0] = 0;
      lStack_498 = 0;
      auStack_490[0] = 0;
      if (param_1 == 4) {
        bStack_5b9 = 0;
      }
      else {
        bStack_5b9 = 0;
        iVar9 = 4;
        do {
          pcVar6 = (char *)param_2[iVar9];
          plStack_3e0 = (long *)&cStack_3d0;
          if (pcVar6 == (char *)0x0) {
                    /* WARNING: Subroutine does not return */
            std::__throw_logic_error("basic_string: construction from null is not valid");
          }
          __n = strlen(pcVar6);
          if (0xf < __n) {
                    /* WARNING: Subroutine does not return */
            operator_new(__n + 1);
          }
          plVar5 = (long *)&cStack_3d0;
          if (__n == 1) {
            cStack_3d0 = *pcVar6;
          }
          else if (__n != 0) {
            memcpy(&cStack_3d0,pcVar6,__n);
            plVar5 = plStack_3e0;
          }
          *(undefined1 *)((long)plVar5 + __n) = 0;
          sStack_3d8 = __n;
          if (__n != 6) {
            if (__n == 8) {
              if (*plStack_3e0 != 0x656372756f732d2d) goto LAB_0029a390;
              if (iVar9 + 1 < param_1) {
                FUN_0022f7e0(&puStack_520,param_2[(long)iVar9 + 1]);
                goto LAB_0029a450;
              }
LAB_0029a70d:
              FUN_002390c0((string *)&puStack_3a0,"convert: unknown argument ",plStack_3e0,__n);
              fprintf(stderr,"halogen-npu: %s\n",puStack_3a0);
              std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
            }
            else {
              if (__n != 5) {
                if (__n == 0xb) {
                  if ((*plStack_3e0 == 0x696e656b6f742d2d) &&
                     (*(int *)((long)plStack_3e0 + 7) == 0x72657a69)) {
                    if (param_1 <= iVar9 + 1) goto LAB_0029a70d;
                    FUN_0022f7e0(&puStack_4c0,param_2[(long)iVar9 + 1]);
                    goto LAB_0029a450;
                  }
                  goto LAB_0029a390;
                }
                    /* try { // try from 0029a772 to 0039a776 has its CatchHandler @ 0029af97 */
                if (((__n != 10) || (*plStack_3e0 != 0x6174732d66692d2d)) ||
                   (bVar1 = bVar3, (short)plStack_3e0[1] != 0x656c)) goto LAB_0029a390;
                goto LAB_0029a457;
              }
              if ((((int)*plStack_3e0 == 0x6e652d2d) && (*(char *)((long)plStack_3e0 + 4) == 'c'))
                 && (iVar9 + 1 < param_1)) {
                    /* try { // try from 0029a8d5 to 0039a8d9 has its CatchHandler @ 0029afc5 */
                    /* try { // try from 0029a8e0 to 0039a8e4 has its CatchHandler @ 0029afa7 */
                FUN_0022f7e0(&puStack_4e0,param_2[(long)iVar9 + 1]);
                goto LAB_0029a450;
              }
              if (((int)*plStack_3e0 == 0x69762d2d) && (*(char *)((long)plStack_3e0 + 4) == 's')) {
                if (iVar9 + 1 < param_1) {
                  FUN_0022f7e0(&puStack_4a0,param_2[(long)iVar9 + 1]);
                  goto LAB_0029a450;
                }
              }
              else if (((int)*plStack_3e0 == 0x75612d2d) &&
                      (*(char *)((long)plStack_3e0 + 4) == 'd')) {
                iVar9 = iVar9 + 1;
                bVar1 = bStack_5b9;
                if (param_1 <= iVar9) goto LAB_0029a70d;
                goto LAB_0029a457;
              }
LAB_0029a390:
              cVar2 = FUN_001a1530(&plStack_3e0,"--form");
              if ((cVar2 == '\0') || (param_1 <= iVar9 + 1)) goto LAB_0029a70d;
              FUN_0022aae0((string *)&puStack_3a0,param_2[(long)iVar9 + 1]);
              cVar2 = FUN_001a1530((string *)&puStack_3a0,&DAT_00465eaa);
              std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
              if (cVar2 == '\0') {
                FUN_0022aae0(&puStack_3c0,param_2[(long)iVar9 + 1]);
                psVar7 = (string *)FUN_0022f940(&puStack_3c0,"convert: unknown form ");
                std::__cxx11::string::string((string *)&puStack_3a0,psVar7);
                fprintf(stderr,"halogen-npu: %s\n",puStack_3a0);
              }
              else {
                FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
                cVar2 = FUN_00252210((string *)&puStack_3a0);
                std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
                if (cVar2 != '\0') {
                  DAT_004dedf8 = 1;
                  goto LAB_0029a450;
                }
                FUN_0022aae0((string *)&puStack_3c0,param_2[1]);
                    /* try { // try from 0029ae3e to 0039ae42 has its CatchHandler @ 0029afd0 */
                psVar7 = (string *)
                         std::__cxx11::string::append
                                   ((string *)&puStack_3c0,": the :qad form is LFM3-1.7B\'s only");
                    /* try { // try from 0029ae43 to 0039ae47 has its CatchHandler @ 0029af9f */
                    /* try { // try from 0029ae48 to 0039ae4c has its CatchHandler @ 0029afd8 */
                std::__cxx11::string::string((string *)&puStack_3a0,psVar7);
                    /* try { // try from 0029ae4d to 0039ae51 has its CatchHandler @ 0029afd0 */
                fprintf(stderr,"halogen-npu: %s\n",puStack_3a0);
              }
              std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
              std::__cxx11::string::_M_dispose((string *)&puStack_3c0);
            }
            psStack_580 = (string *)&plStack_3e0;
            uVar4 = 2;
            std::__cxx11::string::_M_dispose(psStack_580);
            goto LAB_0029a5cb;
          }
          if (((int)*plStack_3e0 == 0x616e2d2d) && (*(short *)((long)plStack_3e0 + 4) == 0x656d)) {
            if (param_1 <= iVar9 + 1) goto LAB_0029a390;
            FUN_0022f7e0(&puStack_540,param_2[(long)iVar9 + 1]);
          }
          else {
            if (((int)*plStack_3e0 != 0x6f662d2d) ||
               ((*(short *)((long)plStack_3e0 + 4) != 0x646c || (param_1 <= iVar9 + 1))))
            goto LAB_0029a390;
            FUN_0022f7e0(&puStack_500,param_2[(long)iVar9 + 1]);
          }
LAB_0029a450:
          iVar9 = iVar9 + 1;
          bVar1 = bStack_5b9;
LAB_0029a457:
                    /* try { // try from 0029a457 to 0039a45b has its CatchHandler @ 0029af9f */
          bStack_5b9 = bVar1;
          if (plStack_3e0 != (long *)&cStack_3d0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(plStack_3e0,CONCAT71(uStack_3cf,cStack_3d0) + 1);
          }
          iVar9 = iVar9 + 1;
        } while (iVar9 < param_1);
      }
      FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
      cVar2 = FUN_00252480((string *)&puStack_3a0);
      std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
      if (cVar2 == '\0') {
        FUN_0022aae0((string *)&puStack_3a0,param_2[1]);
        cVar2 = FUN_00252210((string *)&puStack_3a0);
                    /* try { // try from 0029aa9e to 0039aaa2 has its CatchHandler @ 0029afd0 */
        std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
        puStack_3a0 = auStack_390;
        if (cVar2 != '\0') {
          FUN_0022a990((string *)&puStack_3a0,puStack_4a0,puStack_4a0 + lStack_498);
          puStack_3c0 = auStack_3b0;
          FUN_0022a990(&puStack_3c0,puStack_520,puStack_520 + lStack_518);
          plStack_3e0 = (long *)&cStack_3d0;
          FUN_0022a990(&plStack_3e0,puStack_540,puStack_540 + lStack_538);
          FUN_0022aae0(apuStack_400,param_2[3]);
          FUN_0022aae0(apuStack_420,param_2[2]);
          FUN_0022aae0(asStack_440,param_2[1]);
          uVar4 = FUN_0027f970(asStack_440,apuStack_420,apuStack_400,&plStack_3e0,&puStack_3c0,
                               bStack_5b9,(string *)&puStack_3a0);
                    /* try { // try from 0029abb8 to 0039abbc has its CatchHandler @ 0029afe0 */
          std::__cxx11::string::_M_dispose(asStack_440);
          goto LAB_0029a59f;
        }
        FUN_0022a990((string *)&puStack_3a0,puStack_4c0,puStack_4c0 + lStack_4b8);
        puStack_3c0 = auStack_3b0;
        FUN_0022a990(&puStack_3c0,puStack_4e0,puStack_4e0 + lStack_4d8);
        plStack_3e0 = (long *)&cStack_3d0;
        FUN_0022a990(&plStack_3e0,puStack_500,puStack_500 + lStack_4f8);
        apuStack_400[0] = auStack_3f0;
        FUN_0022a990((string *)apuStack_400,puStack_520,puStack_520 + lStack_518);
                    /* try { // try from 0029acbd to 0039acc1 has its CatchHandler @ 0029afe0 */
                    /* try { // try from 0029accb to 0039accf has its CatchHandler @ 0029af9f */
        apuStack_420[0] = auStack_410;
        FUN_0022a990((string *)apuStack_420,puStack_540,puStack_540 + lStack_538);
        FUN_0022aae0(asStack_440,param_2[3]);
        FUN_0022aae0(asStack_460,param_2[2]);
        FUN_0022aae0(asStack_480,param_2[1]);
        uVar4 = FUN_00296770(asStack_480,asStack_460,asStack_440,(string *)apuStack_420,
                             (string *)apuStack_400,bStack_5b9,&plStack_3e0,&puStack_3c0,
                             (string *)&puStack_3a0);
        std::__cxx11::string::_M_dispose(asStack_480);
        std::__cxx11::string::_M_dispose(asStack_460);
        std::__cxx11::string::_M_dispose(asStack_440);
        std::__cxx11::string::_M_dispose((string *)apuStack_420);
        std::__cxx11::string::_M_dispose((string *)apuStack_400);
      }
      else {
        pcVar6 = getenv("HALOGEN_NPU_FLUX_NO_TE");
        puStack_3a0 = auStack_390;
        FUN_0022a990((string *)&puStack_3a0,puStack_520,puStack_520 + lStack_518);
        puStack_3c0 = auStack_3b0;
        FUN_0022a990(&puStack_3c0,puStack_540,puStack_540 + lStack_538);
        FUN_0022aae0(&plStack_3e0,param_2[3]);
        FUN_0022aae0(apuStack_400,param_2[2]);
        FUN_0022aae0(apuStack_420,param_2[1]);
        uVar4 = FUN_00279f50(apuStack_420,apuStack_400,&plStack_3e0,&puStack_3c0,
                             (string *)&puStack_3a0,pcVar6 == (char *)0x0,bStack_5b9);
LAB_0029a59f:
        psStack_568 = (string *)apuStack_420;
        std::__cxx11::string::_M_dispose(psStack_568);
        std::__cxx11::string::_M_dispose((string *)apuStack_400);
      }
      std::__cxx11::string::_M_dispose((string *)&plStack_3e0);
      std::__cxx11::string::_M_dispose((string *)&puStack_3c0);
      std::__cxx11::string::_M_dispose((string *)&puStack_3a0);
LAB_0029a5cb:
      psStack_588 = (string *)&puStack_540;
      psStack_590 = (string *)&puStack_520;
      psStack_598 = (string *)&puStack_500;
      psStack_5a8 = (string *)&puStack_4e0;
      psStack_5b0 = (string *)&puStack_4c0;
      psStack_5b8 = (string *)&puStack_4a0;
      std::__cxx11::string::_M_dispose(psStack_5b8);
      std::__cxx11::string::_M_dispose(psStack_5b0);
      std::__cxx11::string::_M_dispose(psStack_5a8);
      std::__cxx11::string::_M_dispose(psStack_598);
      std::__cxx11::string::_M_dispose(psStack_590);
      std::__cxx11::string::_M_dispose(psStack_588);
      goto LAB_00299c6e;
    }
  }
LAB_00299c4b:
  fwrite("usage: halogen-npu probe MODEL_DIR | convert MODEL_DIR DEVICES_DIR OUT [--name ID] [--source SRC] [--if-stale] [--form qad] [--vis DIR (a vision tower\'s set)] [--aud DIR (a speech encoder\'s set)] [--fold FILE --enc FILE --tokenizer FILE (a speech model)]\n"
         ,1,0xff,stderr);
  uVar4 = 1;
LAB_00299c6e:
  if (local_560 == alStack_550) {
    return uVar4;
  }
                    /* WARNING: Subroutine does not return */
  operator_delete(local_560,alStack_550[0] + 1);
}

