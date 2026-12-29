
undefined8 FUN_0027e640(undefined8 *param_1)

{
  byte bVar1;
  undefined1 *puVar2;
  char cVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined8 uVar12;
  int *piVar13;
  long lVar14;
  long lVar15;
  long lVar16;
  int *piVar17;
  undefined8 uVar18;
  undefined8 uVar19;
  undefined8 uVar20;
  undefined8 uVar21;
  undefined8 uVar22;
  undefined8 uVar23;
  undefined8 uVar24;
  undefined8 uVar25;
  string *psVar26;
  int *piVar27;
  undefined *puVar28;
  byte bVar29;
  char *pcVar30;
  byte bStack_438;
  byte bStack_410;
  byte bStack_408;
  byte bStack_400;
  undefined2 *puStack_3d0;
  undefined8 *puStack_3c0;
  undefined8 *puStack_3b8;
  undefined1 auStack_3a0 [16];
  undefined8 uStack_390;
  undefined1 *puStack_380;
  undefined8 uStack_378;
  undefined1 uStack_370;
  undefined7 uStack_36f;
  undefined1 *puStack_360;
  undefined8 uStack_358;
  undefined1 auStack_350 [16];
  void *pvStack_340;
  size_t sStack_338;
  void *pvStack_320;
  size_t sStack_318;
  undefined1 *puStack_300;
  undefined8 uStack_2f8;
  undefined1 auStack_2f0 [16];
  long alStack_2e0 [4];
  undefined1 *puStack_2c0;
  undefined8 uStack_2b8;
  undefined1 auStack_2b0 [16];
  undefined4 uStack_2a0;
  undefined1 uStack_29c;
  undefined1 *puStack_298;
  undefined8 uStack_290;
  undefined1 auStack_288 [16];
  undefined8 uStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  undefined8 uStack_260;
  undefined1 auStack_258 [16];
  undefined1 auStack_240 [16];
  undefined8 uStack_230;
  undefined8 uStack_228;
  undefined8 uStack_220;
  undefined8 uStack_218;
  undefined1 *puStack_210;
  undefined8 uStack_208;
  undefined1 auStack_200 [16];
  undefined1 *puStack_1f0;
  undefined8 uStack_1e8;
  undefined1 auStack_1e0 [24];
  undefined4 auStack_1c8 [2];
  undefined8 uStack_1c0;
  undefined4 *puStack_1b8;
  undefined4 *puStack_1b0;
  undefined8 uStack_1a8;
  undefined4 auStack_198 [2];
  undefined8 uStack_190;
  undefined4 *puStack_188;
  undefined4 *puStack_180;
  undefined8 uStack_178;
  undefined4 auStack_168 [2];
  undefined8 uStack_160;
  undefined4 *puStack_158;
  undefined4 *puStack_150;
  undefined8 uStack_148;
  long *aplStack_140 [2];
  long alStack_130 [30];
  
  puStack_298 = auStack_288;
  uStack_278 = 0;
  uStack_270 = 0;
  uStack_268 = 0;
  uStack_260 = 0;
  uStack_2a0 = 0;
  uStack_29c = 0;
  uStack_290 = 0;
  auStack_288[0] = 0;
  uStack_378 = 0;
  uStack_370 = 0;
  auStack_258 = (undefined1  [16])0x0;
  puStack_380 = &uStack_370;
  FUN_0023ab00((string *)aplStack_140,*param_1,param_1[1],"/config.json");
  cVar3 = FUN_002520d0((string *)aplStack_140,&uStack_2a0,&puStack_380);
  if (aplStack_140[0] != alStack_130) {
                    /* WARNING: Subroutine does not return */
    operator_delete(aplStack_140[0],alStack_130[0] + 1);
  }
  if (cVar3 == '\0') {
    fprintf(stderr,"halogen-npu: %s\n",puStack_380);
  }
  else {
    uVar12 = FUN_00232290(&uStack_2a0);
    FUN_0022aae0((string *)aplStack_140,"layer_types");
    piVar13 = (int *)FUN_00228ec0(uVar12,(string *)aplStack_140);
    if (aplStack_140[0] != alStack_130) {
                    /* WARNING: Subroutine does not return */
      operator_delete(aplStack_140[0],alStack_130[0] + 1);
    }
    FUN_0022aae0((string *)aplStack_140,"tie_word_embeddings");
    lVar14 = FUN_00228ec0(uVar12,(string *)aplStack_140);
    if (aplStack_140[0] != alStack_130) {
                    /* WARNING: Subroutine does not return */
      operator_delete(aplStack_140[0],alStack_130[0] + 1);
    }
    FUN_0022aae0((string *)aplStack_140,"conv_bias");
    lVar15 = FUN_00228ec0(uVar12,(string *)aplStack_140);
    if (aplStack_140[0] != alStack_130) {
                    /* WARNING: Subroutine does not return */
      operator_delete(aplStack_140[0],alStack_130[0] + 1);
    }
    if ((piVar13 == (int *)0x0) || (*piVar13 != 4)) {
LAB_0027e82d:
      FUN_0023ab00((string *)aplStack_140,*param_1,param_1[1],
                   "/config.json: not an LFM3 text config");
      fprintf(stderr,"halogen-npu: %s\n",aplStack_140[0]);
    }
    else {
      FUN_0022aae0((string *)aplStack_140,"norm_eps");
      lVar16 = FUN_00228ec0(uVar12,(string *)aplStack_140);
      if (lVar16 == 0) {
        std::__cxx11::string::_M_dispose((string *)aplStack_140);
        goto LAB_0027e82d;
      }
      std::__cxx11::string::_M_dispose((string *)aplStack_140);
      if (((lVar14 != 0) && (bVar29 = *(byte *)(lVar14 + 4), bVar29 != 0)) &&
         ((lVar15 == 0 || (*(char *)(lVar15 + 4) == '\0')))) {
        puStack_360 = auStack_350;
        auStack_350[0] = 0;
        uStack_358 = 0;
        lVar15 = *(long *)(piVar13 + 0xc);
        for (lVar14 = *(long *)(piVar13 + 10); lVar15 != lVar14; lVar14 = lVar14 + 0x58) {
          if (*(long *)(lVar14 + 0x10) == 4) {
            pcVar30 = "C";
            if (**(int **)(lVar14 + 8) != 0x766e6f63) {
              pcVar30 = "W";
            }
          }
          else {
            pcVar30 = "W";
            if ((*(long *)(lVar14 + 0x10) == 0xe) &&
               ((**(long **)(lVar14 + 8) != 0x7474615f6c6c7566 ||
                (pcVar30 = "F", *(long *)((long)*(long **)(lVar14 + 8) + 6) != 0x6e6f69746e657474)))
               ) {
              pcVar30 = "W";
            }
          }
          std::__cxx11::string::append((string *)&puStack_360,pcVar30);
        }
        FUN_0022aae0((string *)aplStack_140,"d1_attention");
        piVar17 = (int *)FUN_00228ec0(&uStack_2a0,(string *)aplStack_140);
        std::__cxx11::string::_M_dispose((string *)aplStack_140);
        bStack_438 = 0;
        puStack_3d0 = &DAT_004648e8;
        bVar1 = bVar29;
        if ((piVar17 != (int *)0x0) && (*piVar17 == 3)) {
          bStack_438 = FUN_001a1530(piVar17 + 2,&UNK_004658b5);
          puStack_3d0 = (undefined2 *)&DAT_00463782;
          bVar1 = 0;
          if (bStack_438 == 0) {
            puStack_3d0 = &DAT_004648e8;
            bVar1 = bVar29;
          }
        }
        puVar2 = puStack_360;
        uVar18 = FUN_00230460(uVar12,"sliding_window",0);
        uVar19 = FUN_00230460(uVar12,"conv_L_cache",0);
        uVar20 = FUN_00230460(uVar12,"head_dim",0x80);
        uVar21 = FUN_00230460(uVar12,"num_key_value_heads",0);
        uVar22 = FUN_00230460(uVar12,"num_attention_heads",0);
        uVar23 = FUN_00230460(uVar12,"vocab_size",0);
        uVar24 = FUN_00230460(uVar12,"intermediate_size",0);
        uVar25 = FUN_00230460(uVar12,"hidden_size",0);
        snprintf((char *)aplStack_140,0x100,"h%lld.i%lld.v%lld.a%lldx%lldx%lld.k%lld.w%lld.%s%s",
                 uVar25,uVar24,uVar23,uVar22,uVar21,uVar20,uVar19,uVar18,puVar2,puStack_3d0);
        FUN_0022aae0((string *)&pvStack_340,(string *)aplStack_140);
        FUN_0022aae0((string *)&pvStack_320,&UNK_0046d8c8);
        if ((sStack_338 == sStack_318) &&
           ((sStack_338 == 0 || (iVar4 = memcmp(pvStack_340,pvStack_320,sStack_338), iVar4 == 0))))
        {
LAB_0027ed57:
          FUN_0022aae0((string *)auStack_240,"vision_config");
          lVar14 = FUN_00228ec0(&uStack_2a0,(string *)auStack_240);
          alStack_2e0[0] = lVar14;
          std::__cxx11::string::_M_dispose((string *)auStack_240);
          if (lVar14 != 0) {
            FUN_0022aae0((string *)auStack_240,"model_type");
            piVar17 = (int *)FUN_00228ec0(lVar14,(string *)auStack_240);
            std::__cxx11::string::_M_dispose((string *)auStack_240);
            FUN_0022aae0((string *)auStack_240,"layer_types");
            piVar27 = (int *)FUN_00228ec0(lVar14,(string *)auStack_240);
            std::__cxx11::string::_M_dispose((string *)auStack_240);
            puStack_2c0 = auStack_2b0;
            uStack_2b8 = 0;
            auStack_2b0[0] = 0;
            if ((piVar27 != (int *)0x0) && (*piVar27 == 4)) {
              lVar15 = *(long *)(piVar27 + 0xc);
              for (lVar14 = *(long *)(piVar27 + 10); lVar14 != lVar15; lVar14 = lVar14 + 0x58) {
                cVar3 = FUN_001a1530(lVar14 + 8,"conv");
                pcVar30 = "c";
                if (cVar3 == '\0') {
                  pcVar30 = "a";
                }
                std::__cxx11::string::append((string *)&puStack_2c0,pcVar30);
              }
            }
            if (((piVar17 != (int *)0x0) && (*piVar17 == 3)) &&
               (cVar3 = FUN_001a1530(piVar17 + 2,"lfm3_vl_vision"), cVar3 != '\0')) {
              lVar14 = FUN_00230880(alStack_2e0,"hidden_size");
              if (((((lVar14 == 0x400) &&
                    (lVar14 = FUN_00230880(alStack_2e0,"intermediate_size"), lVar14 == 0xa00)) &&
                   ((lVar14 = FUN_00230880(alStack_2e0,"num_attention_heads"), lVar14 == 0x10 &&
                    ((lVar14 = FUN_00230880(alStack_2e0,"num_key_value_heads"), lVar14 == 8 &&
                     (lVar14 = FUN_00230880(alStack_2e0,"patch_size"), lVar14 == 0x10)))))) &&
                  (lVar14 = FUN_00230880(alStack_2e0,"temporal_patch_size"), lVar14 == 2)) &&
                 ((((lVar14 = FUN_00230880(alStack_2e0,"spatial_merge_size"), lVar14 == 2 &&
                    (lVar14 = FUN_00230880(alStack_2e0,"conv_kernel_size"), lVar14 == 3)) &&
                   (bStack_408 = FUN_001a1530((string *)&puStack_2c0,"ccacacacacacac"),
                   bStack_408 != 0)) &&
                  ((lVar14 = FUN_00230300(&uStack_2a0,"projector_hidden_size"), lVar14 == 0x1000 &&
                   (lVar14 = FUN_00230300(&uStack_2a0,"downsample_factor"), lVar14 == 2)))))) {
                std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
                bStack_400 = bVar1;
                goto LAB_0027f080;
              }
            }
            FUN_0023ab00((string *)auStack_240,*param_1,param_1[1],
                         ": a vision tower the NPU engine has no program for (it runs LFM3-VL-2B\'s and d1-2B\'s tower)"
                        );
            fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
            std::__cxx11::string::_M_dispose((string *)auStack_240);
            std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
            goto LAB_0027ecd7;
          }
          bStack_400 = 0;
          bStack_408 = bStack_438;
LAB_0027f080:
          FUN_0022aae0((string *)auStack_240,"model_type");
          piVar17 = (int *)FUN_00228ec0(&uStack_2a0,(string *)auStack_240);
          std::__cxx11::string::_M_dispose((string *)auStack_240);
          bStack_410 = 0;
          bVar29 = 0;
          if (((piVar17 != (int *)0x0 & bVar1) != 0) && (bVar29 = 0, *piVar17 == 3)) {
            cVar3 = FUN_001a1530(piVar17 + 2,&UNK_00464497);
            if (cVar3 == '\0') {
              cVar3 = FUN_001a1530(piVar17 + 2,&UNK_00464454);
              bVar29 = 0;
              if (cVar3 == '\0') goto LAB_0027f0be;
            }
            bStack_408 = FUN_00235d00(&uStack_2a0);
            if (bStack_408 == 0) {
              FUN_0023ab00((string *)auStack_240,*param_1,param_1[1],
                           ": a speech encoder the NPU engine has no program for (it runs LFM3-Audio-2B\'s)"
                          );
              fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
LAB_0027f3e2:
              std::__cxx11::string::_M_dispose((string *)auStack_240);
              goto LAB_0027ecd7;
            }
            cVar3 = FUN_00231d70(&uStack_2a0);
            if (cVar3 == '\0') {
              bVar29 = 0;
              bStack_410 = bStack_408;
            }
            else {
              if (bStack_400 == 0) {
                FUN_0023ab00((string *)auStack_240,*param_1,param_1[1],
                             ": an LFM3-Omni checkpoint without LFM3-VL\'s vision tower");
                fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
                goto LAB_0027f3e2;
              }
              bStack_408 = bStack_400;
              bStack_410 = bStack_400;
              bVar29 = bStack_400;
            }
          }
LAB_0027f0be:
          FUN_00247400(&puStack_3c0,param_1);
          if (DAT_004dedf8 == '\0') {
            if (puStack_3c0 != puStack_3b8) goto LAB_0027f108;
            puVar28 = &UNK_00465868;
            pcVar30 = "decision";
            if (bStack_438 == 0) {
              puVar28 = &UNK_00465878;
              pcVar30 = "generate";
              if (((bVar29 == 0) && (puVar28 = &UNK_00465885, bStack_400 == 0)) &&
                 (puVar28 = &UNK_0046586e, bStack_410 != 0)) {
                puVar28 = &UNK_00465890;
              }
            }
            printf("family=lfm3 task=%s base=%s sig=%s\n",pcVar30,puVar28,pvStack_340);
            uVar12 = 0;
          }
          else {
            if (puStack_3c0 == puStack_3b8) {
              FUN_0023ab00((string *)auStack_240,*param_1,param_1[1],
                           ": no GGUF file here (the :qad form reads Liquid\'s QAD-Q4_0 GGUF of LFM3-1.7B from the model\'s directory)"
                          );
              fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
LAB_0027f394:
              std::__cxx11::string::_M_dispose((string *)auStack_240);
            }
            else {
LAB_0027f108:
              if ((long)puStack_3b8 - (long)puStack_3c0 == 0x20) {
                if (bStack_408 != 0) {
                  FUN_0023ab00((string *)auStack_240,*param_1,param_1[1],
                               ": a QAD-Q4_0 GGUF is LFM3-1.7B\'s text model only");
                  fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
                  goto LAB_0027f394;
                }
                puStack_210 = auStack_200;
                auStack_200[0] = 0;
                puStack_1f0 = auStack_1e0;
                puStack_1b8 = auStack_1c8;
                puStack_188 = auStack_198;
                puStack_158 = auStack_168;
                puStack_300 = auStack_2f0;
                auStack_240 = (undefined1  [16])0x0;
                auStack_1e0[0] = 0;
                auStack_2f0[0] = 0;
                lVar14 = *(long *)(piVar13 + 10);
                lVar15 = *(long *)(piVar13 + 0xc);
                uStack_230 = 0;
                uStack_228 = 0;
                uStack_220 = 0x20;
                uStack_218 = 0;
                uStack_208 = 0;
                uStack_1e8 = 0;
                auStack_1c8[0] = 0;
                uStack_1c0 = 0;
                uStack_1a8 = 0;
                auStack_198[0] = 0;
                uStack_190 = 0;
                uStack_178 = 0;
                auStack_168[0] = 0;
                uStack_160 = 0;
                uStack_148 = 0;
                uStack_2f8 = 0;
                uStack_390 = 0;
                auStack_3a0 = (undefined1  [16])0x0;
                puStack_1b0 = puStack_1b8;
                puStack_180 = puStack_188;
                puStack_150 = puStack_158;
                for (; lVar14 != lVar15; lVar14 = lVar14 + 0x58) {
                  FUN_001a2140(auStack_3a0,lVar14 + 8);
                }
                FUN_0023ab00((string *)alStack_2e0,*param_1,param_1[1],&DAT_00466aa1);
                FUN_00230010((string *)&puStack_2c0,(string *)alStack_2e0,*puStack_3c0,
                             puStack_3c0[1]);
                cVar3 = FUN_002a58e0((string *)auStack_240,(string *)&puStack_2c0,
                                     (string *)&puStack_300);
                if (cVar3 == '\0') {
LAB_0027f60d:
                  std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
                  std::__cxx11::string::_M_dispose((string *)alStack_2e0);
                  FUN_0023ab00((string *)alStack_2e0,*param_1,param_1[1],&DAT_0046496d);
                  FUN_00230010((string *)&puStack_2c0,(string *)alStack_2e0,puStack_300,uStack_2f8);
                  fprintf(stderr,"halogen-npu: %s\n",puStack_2c0);
                  std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
                  uVar12 = 2;
                  std::__cxx11::string::_M_dispose((string *)alStack_2e0);
                }
                else {
                  uVar5 = FUN_00230460(uVar12,"conv_L_cache",0);
                  uVar6 = FUN_00230460(uVar12,"head_dim",0x80);
                  uVar7 = FUN_00230460(uVar12,"num_key_value_heads",0);
                  uVar8 = FUN_00230460(uVar12,"num_attention_heads",0);
                  uVar9 = FUN_00230460(uVar12,"vocab_size",0);
                  uVar10 = FUN_00230460(uVar12,"intermediate_size",0);
                  uVar11 = FUN_00230460(uVar12,"hidden_size",0);
                  cVar3 = FUN_00242fa0((string *)auStack_240,uVar11,uVar10,uVar9,uVar8,uVar7,uVar6,
                                       uVar5,auStack_3a0,(string *)&puStack_300);
                  if (cVar3 == '\0') goto LAB_0027f60d;
                  std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
                  std::__cxx11::string::_M_dispose((string *)alStack_2e0);
                  printf("family=lfm3 task=generate base=lfm3-1.7b-qad sig=%s\n",pvStack_340);
                  uVar12 = 0;
                }
                FUN_0019e160(auStack_3a0);
                std::__cxx11::string::_M_dispose((string *)&puStack_300);
                FUN_0029d5f0((string *)auStack_240);
                goto LAB_0027f1c8;
              }
              FUN_001a6a40((string *)alStack_2e0,(long)puStack_3b8 - (long)puStack_3c0 >> 5);
              FUN_0023ab00((string *)&puStack_300,*param_1,param_1[1],&DAT_0046496d);
              FUN_001a9ed0((string *)&puStack_2c0,(string *)&puStack_300,(string *)alStack_2e0);
              psVar26 = (string *)
                        std::__cxx11::string::append
                                  ((string *)&puStack_2c0," GGUF files (it takes exactly one)");
              std::__cxx11::string::string((string *)auStack_240,psVar26);
              fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
              std::__cxx11::string::_M_dispose((string *)auStack_240);
              std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
              std::__cxx11::string::_M_dispose((string *)&puStack_300);
              std::__cxx11::string::_M_dispose((string *)alStack_2e0);
            }
            uVar12 = 2;
          }
LAB_0027f1c8:
          FUN_0019e160(&puStack_3c0);
        }
        else {
          FUN_0023ab00((string *)auStack_240,pvStack_320,sStack_318,&DAT_00463782);
          if (sStack_338 == auStack_240._8_8_) {
            if (sStack_338 != 0) {
              iVar4 = memcmp(pvStack_340,(void *)auStack_240._0_8_,sStack_338);
              if (iVar4 != 0) goto LAB_0027ec3b;
            }
            std::__cxx11::string::_M_dispose((string *)auStack_240);
            goto LAB_0027ed57;
          }
LAB_0027ec3b:
          std::__cxx11::string::_M_dispose((string *)auStack_240);
          FUN_0023ab00((string *)alStack_2e0,*param_1,param_1[1],
                       ": an LFM3 shape the NPU engine has no program for (");
          FUN_00230010((string *)&puStack_2c0,(string *)alStack_2e0,pvStack_340,sStack_338);
          psVar26 = (string *)
                    std::__cxx11::string::append
                              ((string *)&puStack_2c0,"; it runs LFM3-1.7B and d1-2B\'s shapes)");
          std::__cxx11::string::string((string *)auStack_240,psVar26);
          fprintf(stderr,"halogen-npu: %s\n",auStack_240._0_8_);
          std::__cxx11::string::_M_dispose((string *)auStack_240);
          std::__cxx11::string::_M_dispose((string *)&puStack_2c0);
          std::__cxx11::string::_M_dispose((string *)alStack_2e0);
LAB_0027ecd7:
          uVar12 = 2;
        }
        std::__cxx11::string::_M_dispose((string *)&pvStack_320);
        std::__cxx11::string::_M_dispose((string *)&pvStack_340);
        std::__cxx11::string::_M_dispose((string *)&puStack_360);
        goto LAB_0027e86e;
      }
      FUN_0023ab00((string *)aplStack_140,*param_1,param_1[1],
                   ": an LFM3 checkpoint the NPU engine does not cover (an untied head or a conv bias)"
                  );
      fprintf(stderr,"halogen-npu: %s\n",aplStack_140[0]);
    }
    std::__cxx11::string::_M_dispose((string *)aplStack_140);
  }
  uVar12 = 2;
LAB_0027e86e:
  if (puStack_380 == &uStack_370) {
    FUN_00234b80(&uStack_2a0);
    return uVar12;
  }
                    /* WARNING: Subroutine does not return */
  operator_delete(puStack_380,CONCAT71(uStack_36f,uStack_370) + 1);
}

