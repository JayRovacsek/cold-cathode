
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined4 FUN_0702bc30(int param_1,long param_2)

{
  _Rb_tree_node_base *p_Var1;
  char *pcVar2;
  undefined8 ***pppuVar3;
  int iVar4;
  bool bVar5;
  ulong *__src;
  size_t __n;
  size_t ****ppppsVar6;
  char cVar7;
  int iVar8;
  uint uVar9;
  undefined8 ***pppuVar10;
  size_t ***pppsVar11;
  size_t ****__dest;
  long *plVar12;
  ulong uVar13;
  int *piVar14;
  FILE *pFVar15;
  size_t sVar16;
  void *pvVar17;
  ulong *puVar18;
  void *pvVar19;
  _Rb_tree_node_base *p_Var20;
  size_t ***pppsVar21;
  ulong uVar22;
  ulong uVar23;
  undefined8 ****ppppuVar24;
  ulong uVar25;
  undefined8 ***pppuVar26;
  long lVar27;
  undefined8 ****ppppuVar28;
  undefined4 *puVar29;
  ulong uVar30;
  undefined4 *puVar31;
  undefined4 *puVar32;
  long *plVar33;
  int iVar34;
  undefined4 uVar35;
  long *plVar36;
  long *__src_00;
  long *plVar37;
  undefined1 *puVar38;
  undefined4 *puVar39;
  undefined8 ****ppppuVar40;
  undefined8 ****ppppuVar41;
  ulong uVar42;
  int *piVar43;
  long lVar44;
  size_t sVar45;
  undefined8 *puVar46;
  long *plVar47;
  bool bVar48;
  int *local_318;
  undefined4 *local_310;
  int *local_300;
  undefined8 local_2f8;
  undefined8 ***pppuStack_2f0;
  undefined1 local_2e8;
  undefined2 uStack_2e7;
  undefined1 uStack_2e5;
  undefined1 uStack_2e4;
  char cStack_2e3;
  undefined1 uStack_2e2;
  undefined1 uStack_2e1;
  undefined1 uStack_2e0;
  uint local_2d4;
  long *local_2d0;
  int *local_2c8;
  undefined4 local_2bc;
  undefined8 local_2b8;
  void *local_2b0;
  size_t ***local_2a8;
  undefined8 ***pppuStack_2a0;
  undefined8 ***local_298;
  void **ppvStack_290;
  undefined8 local_288;
  undefined8 *****local_280;
  uint *local_278;
  undefined8 *local_270;
  undefined8 *local_268;
  undefined8 ***local_248;
  undefined8 ***local_240;
  int *local_238;
  int *piStack_230;
  int *local_228;
  void *local_218;
  undefined8 *local_210;
  ulong *local_208;
  size_t local_200;
  ulong local_1f8 [2];
  long *local_1e8;
  long local_1e0;
  size_t ****local_1d8;
  size_t ***local_1d0;
  undefined8 ****local_1c8;
  _Rb_tree_node_base *local_1c0;
  _Rb_tree_node_base *local_1b8;
  undefined8 local_1b0;
  long *local_1a8;
  long *plStack_1a0;
  long *local_198;
  long *local_188;
  long *plStack_180;
  long *local_178;
  int *local_170;
  undefined8 local_168;
  long *local_160;
  ulong local_158;
  size_t local_150;
  char *local_148;
  long local_140;
  char local_138;
  undefined7 uStack_137;
  void *local_128;
  long local_120;
  long local_118;
  ulong local_110;
  ulong local_108;
  int *local_100;
  undefined8 local_f8;
  undefined8 local_f0;
  size_t *local_e8;
  undefined8 local_e0;
  undefined1 local_d8;
  undefined7 uStack_d7;
  undefined8 **local_c8;
  undefined4 local_c0 [2];
  undefined4 *local_b8;
  undefined4 *local_b0;
  undefined4 *local_a8;
  undefined8 local_a0;
  void *local_98;
  undefined8 uStack_90;
  long local_88;
  ulong local_80;
  void *local_78;
  ulong local_70;
  void *local_68;
  long local_60;
  long local_58;
  long *local_50 [2];
  long local_40 [2];
  
  local_148 = &local_138;
  local_140 = 0;
  local_138 = '\0';
  local_188 = (long *)0x0;
  plStack_180 = (long *)0x0;
  local_178 = (long *)0x0;
  local_2d4 = 0x3ca00;
  local_2b0 = (void *)CONCAT44(local_2b0._4_4_,param_1);
  if (2 < param_1) {
    iVar34 = 2;
    local_310 = (undefined4 *)0x3c90d;
    lVar27 = 0x3c8ec;
    local_168 = 0;
    do {
      pcVar2 = *(char **)(param_2 + (long)iVar34 * 8);
      pppsVar11 = (size_t ***)&local_298;
      local_2a8 = pppsVar11;
      if (pcVar2 == (char *)0x0) {
        std::__throw_logic_error("basic_string: construction from null is not valid");
LAB_0702e6ae:
                    /* WARNING: Subroutine does not return */
        std::__throw_length_error("basic_string::_M_create");
      }
      pppuVar10 = (undefined8 ***)strlen(pcVar2);
      if ((undefined8 ***)0xf < pppuVar10) {
        if ((long)pppuVar10 < 0) goto LAB_0702e6ae;
        if ((long)((long)pppuVar10 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
          std::__throw_bad_alloc();
        }
        pppsVar11 = operator_new((long)pppuVar10 + 1U);
        local_2a8 = pppsVar11;
        local_298 = pppuVar10;
      }
      if (pppuVar10 != (undefined8 ***)0x0) {
        if (pppuVar10 == (undefined8 ***)0x1) {
          *(char *)pppsVar11 = *pcVar2;
        }
        else {
          memcpy(pppsVar11,pcVar2,(size_t)pppuVar10);
        }
      }
      pppsVar21 = local_2a8;
      *(char *)((long)pppsVar11 + (long)pppuVar10) = '\0';
      pppuStack_2a0 = pppuVar10;
      switch(pppuVar10) {
      case (undefined8 ***)0x0:
        goto switchD_0702bd71_caseD_0;
      default:
        break;
      case (undefined8 ***)0x2:
        iVar8 = bcmp(local_2a8,&DAT_0015dd02,(size_t)pppuVar10);
        if (iVar8 != 0) break;
LAB_0702bdbd:
        fwrite("usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]\n  ROWS: JSON lines with \"cat\" and \"ids\" (a model\'s own replies; plain text, gunzip first)\n  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);\n                default version 1 (no tag), what every engine before it reads\n  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)\n  --vocab V     the vocabulary size (default 248320)\n"
               ,0x1ff,1,_stderr);
        bVar48 = false;
        local_2bc = 0;
        iVar8 = iVar34;
        goto LAB_0702c031;
      case (undefined8 ***)0x6:
        iVar8 = bcmp(local_2a8,"--help",(size_t)pppuVar10);
        if (iVar8 == 0) goto LAB_0702bdbd;
        break;
      case (undefined8 ***)0x7:
        iVar8 = bcmp(local_2a8,"--vocab",(size_t)pppuVar10);
        if ((iVar8 == 0) && (iVar34 + 1 < (int)local_2b0)) {
          local_2d4 = __isoc23_strtoul(*(undefined8 *)(param_2 + (long)(iVar34 + 1) * 8),0,10);
LAB_0702be93:
          bVar48 = true;
          iVar8 = iVar34 + 1;
        }
        else {
          if ((*(int *)((long)pppsVar21 + 3) != 0x64656464 || *(int *)pppsVar21 != 0x64612d2d) ||
             (iVar8 = iVar34 + 1, (int)local_2b0 <= iVar8)) break;
          pcVar2 = *(char **)(param_2 + (long)iVar8 * 8);
          __dest = (size_t ****)&local_1c8;
          local_1d8 = __dest;
          if (pcVar2 == (char *)0x0) {
            std::__throw_logic_error("basic_string: construction from null is not valid");
LAB_0702e786:
                    /* WARNING: Subroutine does not return */
            std::__throw_length_error("basic_string::_M_create");
          }
          pppsVar11 = (size_t ***)strlen(pcVar2);
          if ((size_t ***)0xf < pppsVar11) {
            if ((long)pppsVar11 < 0) goto LAB_0702e786;
            if ((long)((long)pppsVar11 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
              std::__throw_bad_alloc();
            }
            __dest = operator_new((long)pppsVar11 + 1U);
            local_1d8 = __dest;
            local_1c8 = (undefined8 ****)pppsVar11;
          }
          if (pppsVar11 != (size_t ***)0x0) {
            if (pppsVar11 == (size_t ***)0x1) {
              *(char *)__dest = *pcVar2;
            }
            else {
              memcpy(__dest,pcVar2,(size_t)pppsVar11);
            }
          }
          ppppsVar6 = local_1d8;
          *(char *)((long)__dest + (long)pppsVar11) = '\0';
          local_1d0 = pppsVar11;
          if (((pppsVar11 == (size_t ***)0x0) ||
              (pvVar17 = memchr(local_1d8,0x3a,(size_t)pppsVar11), pvVar17 == (void *)0x0)) ||
             (lVar44 = (long)pvVar17 - (long)ppppsVar6, lVar44 == -1)) {
            fwrite("usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]\n  ROWS: JSON lines with \"cat\" and \"ids\" (a model\'s own replies; plain text, gunzip first)\n  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);\n                default version 1 (no tag), what every engine before it reads\n  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)\n  --vocab V     the vocabulary size (default 248320)\n"
                   ,0x1ff,1,_stderr);
            local_2bc = 2;
            bVar48 = false;
          }
          else {
            lVar27 = __isoc23_strtoll(ppppsVar6,0,10);
            local_310 = (undefined4 *)__isoc23_strtoll((char *)((long)local_1d8 + lVar44 + 1),0,10);
            bVar48 = true;
          }
          if ((undefined8 *****)local_1d8 != &local_1c8) {
                    /* WARNING: Subroutine does not return */
            operator_delete(local_1d8,(long)local_1c8 + 1);
          }
        }
        goto LAB_0702c031;
      case (undefined8 ***)0xa:
        if (*(short *)(local_2a8 + 1) == 0x6469 && *local_2a8 == (size_t **)0x2d6261636f762d2d) {
          if (iVar34 + 1 < (int)local_2b0) {
            local_168 = __isoc23_strtoul(*(undefined8 *)(param_2 + (long)(iVar34 + 1) * 8),0,10);
            goto LAB_0702be93;
          }
        }
      }
      if (*(char *)pppsVar21 == '-') {
        bVar48 = false;
        fprintf(_stderr,"draft-vocab: unknown option %s\n",pppsVar21);
        fwrite("usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]\n  ROWS: JSON lines with \"cat\" and \"ids\" (a model\'s own replies; plain text, gunzip first)\n  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);\n                default version 1 (no tag), what every engine before it reads\n  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)\n  --vocab V     the vocabulary size (default 248320)\n"
               ,0x1ff,1,_stderr);
        local_2bc = 2;
        iVar8 = iVar34;
      }
      else {
switchD_0702bd71_caseD_0:
        plVar33 = plStack_180;
        pppsVar11 = local_2a8;
        if (local_140 == 0) {
          bVar48 = true;
          std::__cxx11::string::_M_assign((string *)&local_148,(string *)&local_2a8);
          iVar8 = iVar34;
        }
        else if (plStack_180 == local_178) {
          bVar48 = true;
          FUN_06fc9d30(&local_188);
          iVar8 = iVar34;
        }
        else {
          plVar12 = plStack_180 + 2;
          *plStack_180 = (long)plVar12;
          if ((undefined8 ***)0xf < pppuVar10) {
            if ((long)pppuVar10 < 0) {
                    /* WARNING: Subroutine does not return */
              std::__throw_length_error("basic_string::_M_create");
            }
            if ((long)((long)pppuVar10 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
              std::__throw_bad_alloc();
            }
            plVar12 = operator_new((long)pppuVar10 + 1U);
            *plVar33 = (long)plVar12;
            plVar33[2] = (long)pppuVar10;
          }
          if (pppuVar10 != (undefined8 ***)0x0) {
            if (pppuVar10 == (undefined8 ***)0x1) {
              *(char *)plVar12 = *(char *)pppsVar11;
            }
            else {
              memcpy(plVar12,pppsVar11,(size_t)pppuVar10);
            }
          }
          plVar33[1] = (long)pppuVar10;
          *(char *)((long)plVar12 + (long)pppuVar10) = '\0';
          plStack_180 = plStack_180 + 4;
          bVar48 = true;
          iVar8 = iVar34;
        }
      }
LAB_0702c031:
      if ((undefined8 ****)local_2a8 != &local_298) {
                    /* WARNING: Subroutine does not return */
        operator_delete(local_2a8,(long)local_298 + 1);
      }
      if (!bVar48) {
        uVar35 = local_2bc;
        if (local_188 != plStack_180) goto LAB_0702e50c;
        goto LAB_0702e54e;
      }
      iVar34 = iVar8 + 1;
    } while (iVar34 < (int)local_2b0);
    if ((local_140 != 0) && (local_188 != plStack_180)) {
      if ((-1 < lVar27) &&
         ((lVar27 < (long)local_310 && (uVar42 = (ulong)local_2d4, (long)local_310 <= (long)uVar42))
         )) {
        local_2b0 = operator_new(uVar42);
        lVar44 = (long)local_2b0 + uVar42;
        local_2c8 = (int *)0x0;
        local_110 = uVar42;
        local_68 = local_2b0;
        local_58 = lVar44;
        memset(local_2b0,0,uVar42);
        local_170 = (int *)0x0;
        local_100 = (int *)0x0;
        local_60 = lVar44;
        do {
          while( true ) {
            piVar43 = local_100;
            *(undefined1 *)((long)local_2b0 + lVar27) = 1;
            if (piVar43 != local_170) break;
            uVar42 = (long)piVar43 - (long)local_2c8;
            if (uVar42 == 0x7ffffffffffffffc) {
                    /* WARNING: Subroutine does not return */
              std::__throw_length_error("vector::_M_realloc_append");
            }
            uVar13 = (long)uVar42 >> 2;
            uVar22 = uVar13 + (uVar13 == 0);
            uVar25 = uVar22 + uVar13;
            if (0x1ffffffffffffffe < uVar25) {
              uVar25 = 0x1fffffffffffffff;
            }
            uVar23 = 0x1fffffffffffffff;
            if (!CARRY8(uVar22,uVar13)) {
              uVar23 = uVar25;
            }
            piVar14 = operator_new(uVar23 * 4);
            piVar43 = local_2c8;
            *(int *)((long)piVar14 + uVar42) = (int)lVar27;
            if (0 < (long)uVar42) {
              memcpy(piVar14,local_2c8,uVar42);
            }
            if (piVar43 != (int *)0x0) {
                    /* WARNING: Subroutine does not return */
              operator_delete(piVar43,uVar42);
            }
            piVar43 = (int *)(uVar42 + (long)piVar14);
            local_170 = piVar14 + uVar23;
            local_100 = piVar43 + 1;
            lVar27 = lVar27 + 1;
            local_2c8 = piVar14;
            if (local_310 == (undefined4 *)lVar27) goto LAB_0702c318;
          }
          *piVar43 = (int)lVar27;
          local_100 = piVar43 + 1;
          lVar27 = lVar27 + 1;
        } while (local_310 != (undefined4 *)lVar27);
LAB_0702c318:
        plVar33 = local_188;
        local_1c0 = (_Rb_tree_node_base *)&local_1d0;
        local_1d0 = (size_t ***)((ulong)local_1d0 & 0xffffffff00000000);
        local_1c8 = (undefined8 ****)0x0;
        local_1b0 = 0;
        local_f0 = 0;
        local_f8 = 0;
        local_208 = local_1f8;
        local_200 = 0;
        local_1f8[0] = local_1f8[0] & 0xffffffffffffff00;
        local_e8 = (size_t *)&local_d8;
        local_e0 = 0;
        local_d8 = 0;
        local_98 = (void *)0x0;
        uStack_90 = 0;
        local_88 = 0;
        local_2d0 = plStack_180;
        local_1b8 = local_1c0;
        if (local_188 == plStack_180) {
          local_218 = (void *)0x0;
          lVar27 = 0;
          puVar46 = (undefined8 *)0x0;
          local_210 = (undefined8 *)0x0;
          local_2b8 = piVar43;
LAB_0702c7c9:
          do {
            pppsVar11 = (size_t ***)&local_298;
            pcVar2 = *(char **)((long)&PTR_s_chat_en_07408eb0 + lVar27);
            local_2a8 = pppsVar11;
            if (pcVar2 == (char *)0x0) {
              std::__throw_logic_error("basic_string: construction from null is not valid");
              goto LAB_0702e6de;
            }
            pppuVar10 = (undefined8 ***)strlen(pcVar2);
            if ((undefined8 ***)0xf < pppuVar10) {
              if ((long)pppuVar10 < 0) {
                    /* WARNING: Subroutine does not return */
                std::__throw_length_error("basic_string::_M_create");
              }
              if ((long)((long)pppuVar10 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
                std::__throw_bad_alloc();
              }
              pppsVar11 = operator_new((long)pppuVar10 + 1U);
              local_298 = pppuVar10;
              local_2a8 = pppsVar11;
            }
            if (pppuVar10 != (undefined8 ***)0x0) {
              if (pppuVar10 == (undefined8 ***)0x1) {
                *(char *)pppsVar11 = *pcVar2;
              }
              else {
                memcpy(pppsVar11,pcVar2,(size_t)pppuVar10);
              }
            }
            pppsVar21 = local_2a8;
            *(char *)((long)pppsVar11 + (long)pppuVar10) = '\0';
            ppppuVar24 = &local_1d0;
            pppuStack_2a0 = pppuVar10;
            if (local_1c8 != (undefined8 ****)0x0) {
              ppppuVar24 = local_1c8;
              ppppuVar40 = &local_1d0;
              do {
                ppppuVar41 = ppppuVar40;
                ppppuVar28 = ppppuVar24;
                pppuVar3 = ppppuVar28[5];
                pppuVar26 = pppuVar3;
                if (pppuVar10 < pppuVar3) {
                  pppuVar26 = pppuVar10;
                }
                if ((pppuVar26 == (undefined8 ***)0x0) ||
                   (uVar9 = memcmp(ppppuVar28[4],pppsVar21,(size_t)pppuVar26), uVar9 == 0)) {
                  lVar44 = (long)pppuVar3 - (long)pppuVar10;
                  if (lVar44 < -0x7fffffff) {
                    lVar44 = -0x80000000;
                  }
                  if (0x7ffffffe < lVar44) {
                    lVar44 = 0x7fffffff;
                  }
                  uVar9 = (uint)lVar44;
                }
                ppppuVar40 = ppppuVar28;
                if ((int)uVar9 < 0) {
                  ppppuVar40 = ppppuVar41;
                }
                ppppuVar24 = (undefined8 ****)ppppuVar28[(ulong)(uVar9 >> 0x1f) + 2];
              } while ((undefined8 ****)ppppuVar28[(ulong)(uVar9 >> 0x1f) + 2] !=
                       (undefined8 ****)0x0);
              ppppuVar24 = &local_1d0;
              if (ppppuVar40 != &local_1d0) {
                ppppuVar24 = ppppuVar28;
                if ((int)uVar9 < 0) {
                  ppppuVar24 = ppppuVar41;
                }
                pppuVar3 = ppppuVar24[5];
                pppuVar26 = pppuVar10;
                if (pppuVar3 < pppuVar10) {
                  pppuVar26 = pppuVar3;
                }
                if (pppuVar26 == (undefined8 ***)0x0) {
LAB_0702c952:
                  lVar44 = (long)pppuVar10 - (long)pppuVar3;
                  if (lVar44 < -0x7fffffff) {
                    lVar44 = -0x80000000;
                  }
                  if (0x7ffffffe < lVar44) {
                    lVar44 = 0x7fffffff;
                  }
                  iVar34 = (int)lVar44;
                }
                else {
                  if ((int)uVar9 < 0) {
                    ppppuVar28 = ppppuVar41;
                  }
                  iVar34 = memcmp(pppsVar21,ppppuVar28[4],(size_t)pppuVar26);
                  if (iVar34 == 0) goto LAB_0702c952;
                }
                ppppuVar24 = ppppuVar40;
                if (iVar34 < 0) {
                  ppppuVar24 = &local_1d0;
                }
              }
            }
            if ((undefined8 ****)pppsVar21 != &local_298) {
                    /* WARNING: Subroutine does not return */
              operator_delete(pppsVar21,(long)local_298 + 1);
            }
            if (ppppuVar24 == &local_1d0) {
              fprintf(_stderr,
                      "draft-vocab: no rows of category %s (the base needs chat-en, code and agent)\n"
                      ,pcVar2);
              goto joined_r0x0702e627;
            }
            if (puVar46 == local_210) {
              uVar42 = (long)puVar46 - (long)local_218;
              if (uVar42 == 0x7ffffffffffffff8) {
                    /* WARNING: Subroutine does not return */
                std::__throw_length_error("vector::_M_realloc_append");
              }
              uVar13 = (long)uVar42 >> 3;
              uVar22 = uVar13 + (uVar13 == 0);
              uVar25 = uVar22 + uVar13;
              if (0xffffffffffffffe < uVar25) {
                uVar25 = 0xfffffffffffffff;
              }
              if (CARRY8(uVar22,uVar13)) {
                uVar25 = 0xfffffffffffffff;
              }
              pvVar19 = operator_new(uVar25 * 8);
              pvVar17 = local_218;
              *(undefined8 *****)((long)pvVar19 + uVar42) = ppppuVar24 + 8;
              if (0 < (long)uVar42) {
                memcpy(pvVar19,local_218,uVar42);
              }
              if (pvVar17 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
                operator_delete(pvVar17,uVar42);
              }
              local_210 = (undefined8 *)((long)pvVar19 + uVar25 * 8);
              puVar46 = (undefined8 *)((long)pvVar19 + uVar42 + 8);
              lVar27 = lVar27 + 8;
              local_218 = pvVar19;
              if (lVar27 == 0x18) break;
              goto LAB_0702c7c9;
            }
            *puVar46 = ppppuVar24 + 8;
            puVar46 = puVar46 + 1;
            lVar27 = lVar27 + 8;
          } while (lVar27 != 0x18);
          FUN_0702f630(&local_128,local_218,puVar46,&local_68,local_2d4);
          local_b0 = local_c0;
          local_c0[0] = 0;
          local_b8 = (undefined4 *)0x0;
          local_a0 = 0;
          local_a8 = local_b0;
          for (p_Var20 = local_1c0; p_Var20 != (_Rb_tree_node_base *)&local_1d0;
              p_Var20 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var20)) {
            lVar27 = *(long *)(p_Var20 + 0x40);
            lVar44 = *(long *)(p_Var20 + 0x48);
            if (lVar44 == lVar27) {
              local_2d0 = (long *)0x0;
              puVar39 = (undefined4 *)0x0;
              local_310 = (undefined4 *)0x0;
            }
            else {
              p_Var1 = p_Var20 + 0x40;
              local_2d0 = (long *)0x0;
              puVar39 = (undefined4 *)0x0;
              local_310 = (undefined4 *)0x0;
              puVar29 = (undefined4 *)0x0;
              puVar31 = (undefined4 *)0x0;
              uVar42 = 0;
              do {
                if ((0 < *(long *)(lVar27 + uVar42 * 8)) &&
                   (*(char *)((long)local_2b0 + uVar42) == '\0')) {
                  if (puVar39 == puVar31) {
                    uVar25 = (long)puVar31 - (long)puVar29;
                    if (uVar25 == 0x7ffffffffffffffc) {
                    /* WARNING: Subroutine does not return */
                      std::__throw_length_error("vector::_M_realloc_append");
                    }
                    uVar22 = (long)uVar25 >> 2;
                    uVar23 = uVar22 + (uVar22 == 0);
                    uVar13 = uVar23 + uVar22;
                    if (0x1ffffffffffffffe < uVar13) {
                      uVar13 = 0x1fffffffffffffff;
                    }
                    uVar30 = 0x1fffffffffffffff;
                    if (!CARRY8(uVar23,uVar22)) {
                      uVar30 = uVar13;
                    }
                    local_310 = operator_new(uVar30 * 4);
                    *(int *)((long)local_310 + uVar25) = (int)uVar42;
                    if (0 < (long)uVar25) {
                      memcpy(local_310,puVar29,uVar25);
                    }
                    if (puVar29 != (undefined4 *)0x0) {
                    /* WARNING: Subroutine does not return */
                      operator_delete(puVar29,uVar25);
                    }
                    puVar39 = (undefined4 *)((long)local_310 + uVar25 + 4);
                    puVar31 = local_310 + uVar30;
                    puVar29 = local_310;
                    local_2d0 = (long *)puVar31;
                  }
                  else {
                    *puVar39 = (int)uVar42;
                    puVar39 = puVar39 + 1;
                  }
                }
                uVar42 = uVar42 + 1;
              } while (uVar42 < (ulong)(lVar44 - lVar27 >> 3));
              if (puVar29 != puVar39) {
                lVar27 = (long)puVar39 - (long)puVar29 >> 2;
                uVar25 = (lVar27 - (lVar27 + 1 >> 0x3f)) + 1 >> 1;
                uVar42 = uVar25;
                if (lVar27 < 1) goto LAB_0702ccd9;
                goto LAB_0702ccb0;
              }
            }
            puVar46 = (undefined8 *)FUN_07033220(&local_c8,p_Var20 + 0x20);
            pvVar17 = (void *)*puVar46;
            lVar27 = puVar46[2];
            *puVar46 = local_310;
            puVar46[1] = puVar39;
            puVar46[2] = local_2d0;
            if (pvVar17 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
              operator_delete(pvVar17,lVar27 - (long)pvVar17);
            }
          }
          plVar33 = (long *)0x0;
          local_158 = 0x7ffffffffffffffa;
          lVar27 = 0;
          plVar12 = (long *)0x0;
          local_2d0 = (long *)0x0;
          do {
            pppsVar11 = (size_t ***)&local_298;
            pcVar2 = *(char **)((long)&PTR_DAT_07408ed0 + lVar27);
            uStack_2e4 = 0x2d;
            local_2e8 = 99;
            uStack_2e7 = 0x646f;
            uStack_2e5 = 0x65;
            pppuStack_2f0 = (undefined8 ***)0x5;
            cStack_2e3 = '\0';
            local_2f8 = (size_t ***)&local_2e8;
            sVar16 = strlen(pcVar2);
            if (local_158 < sVar16) {
LAB_0702e6de:
                    /* WARNING: Subroutine does not return */
              std::__throw_length_error("basic_string::append");
            }
            if (sVar16 < 0xb) {
              pppsVar21 = (size_t ***)&local_2e8;
              if (sVar16 != 0) {
                if (sVar16 == 1) {
                  cStack_2e3 = *pcVar2;
                }
                else {
                  memcpy(&cStack_2e3,pcVar2,sVar16);
                }
              }
            }
            else {
              std::__cxx11::string::_M_mutate((string *)&local_2f8,5,0,pcVar2,sVar16);
              pppsVar21 = local_2f8;
            }
            pppuVar10 = (undefined8 ***)(sVar16 + 5);
            *(char *)((long)pppsVar21 + (long)pppuVar10) = '\0';
            if (local_2f8 == (size_t ***)&local_2e8) {
              pppuStack_2f0 = pppuVar10;
              local_2a8 = pppsVar11;
              memcpy(pppsVar11,&local_2e8,sVar16 + 6);
            }
            else {
              local_2a8 = local_2f8;
              local_298 = (undefined8 ***)
                          CONCAT17(uStack_2e1,
                                   CONCAT16(uStack_2e2,
                                            CONCAT15(cStack_2e3,
                                                     CONCAT14(uStack_2e4,
                                                              CONCAT13(uStack_2e5,
                                                                       CONCAT21(uStack_2e7,local_2e8
                                                                               ))))));
              pppsVar11 = local_2f8;
            }
            pppuStack_2f0 = (undefined8 ***)0x0;
            local_2e8 = 0;
            ppppuVar24 = &local_1d0;
            local_2f8 = (size_t ***)&local_2e8;
            pppuStack_2a0 = pppuVar10;
            if (local_1c8 != (undefined8 ****)0x0) {
              ppppuVar24 = local_1c8;
              ppppuVar40 = &local_1d0;
              do {
                ppppuVar41 = ppppuVar40;
                ppppuVar28 = ppppuVar24;
                pppuVar3 = ppppuVar28[5];
                pppuVar26 = pppuVar3;
                if (pppuVar10 < pppuVar3) {
                  pppuVar26 = pppuVar10;
                }
                if ((pppuVar26 == (undefined8 ***)0x0) ||
                   (uVar9 = memcmp(ppppuVar28[4],pppsVar11,(size_t)pppuVar26), uVar9 == 0)) {
                  lVar44 = (long)pppuVar3 - (long)pppuVar10;
                  if (lVar44 < -0x7fffffff) {
                    lVar44 = -0x80000000;
                  }
                  if (0x7ffffffe < lVar44) {
                    lVar44 = 0x7fffffff;
                  }
                  uVar9 = (uint)lVar44;
                }
                ppppuVar40 = ppppuVar28;
                if ((int)uVar9 < 0) {
                  ppppuVar40 = ppppuVar41;
                }
                ppppuVar24 = (undefined8 ****)ppppuVar28[(ulong)(uVar9 >> 0x1f) + 2];
              } while ((undefined8 ****)ppppuVar28[(ulong)(uVar9 >> 0x1f) + 2] !=
                       (undefined8 ****)0x0);
              ppppuVar24 = &local_1d0;
              if (ppppuVar40 != &local_1d0) {
                ppppuVar24 = ppppuVar28;
                if ((int)uVar9 < 0) {
                  ppppuVar24 = ppppuVar41;
                }
                pppuVar3 = ppppuVar24[5];
                pppuVar26 = pppuVar10;
                if (pppuVar3 < pppuVar10) {
                  pppuVar26 = pppuVar3;
                }
                if (pppuVar26 == (undefined8 ***)0x0) {
LAB_0702d042:
                  lVar44 = (long)pppuVar10 - (long)pppuVar3;
                  if (lVar44 < -0x7fffffff) {
                    lVar44 = -0x80000000;
                  }
                  if (0x7ffffffe < lVar44) {
                    lVar44 = 0x7fffffff;
                  }
                  iVar34 = (int)lVar44;
                }
                else {
                  if ((int)uVar9 < 0) {
                    ppppuVar28 = ppppuVar41;
                  }
                  iVar34 = memcmp(pppsVar11,ppppuVar28[4],(size_t)pppuVar26);
                  if (iVar34 == 0) goto LAB_0702d042;
                }
                ppppuVar24 = ppppuVar40;
                if (iVar34 < 0) {
                  ppppuVar24 = &local_1d0;
                }
              }
            }
            if ((undefined8 ****)pppsVar11 != &local_298) {
                    /* WARNING: Subroutine does not return */
              operator_delete(pppsVar11,(long)local_298 + 1);
            }
            if (ppppuVar24 != &local_1d0) {
              if (plVar12 == local_2d0) {
                uVar42 = (long)plVar12 - (long)plVar33;
                if (uVar42 == 0x7ffffffffffffff8) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_length_error("vector::_M_realloc_append");
                }
                uVar13 = (long)uVar42 >> 3;
                uVar22 = uVar13 + (uVar13 == 0);
                uVar25 = uVar22 + uVar13;
                if (0xffffffffffffffe < uVar25) {
                  uVar25 = 0xfffffffffffffff;
                }
                if (CARRY8(uVar22,uVar13)) {
                  uVar25 = 0xfffffffffffffff;
                }
                plVar37 = operator_new(uVar25 * 8);
                *(undefined8 *****)((long)plVar37 + uVar42) = ppppuVar24 + 8;
                if (0 < (long)uVar42) {
                  memcpy(plVar37,plVar33,uVar42);
                }
                if (plVar33 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
                  operator_delete(plVar33,uVar42);
                }
                plVar12 = (long *)((long)plVar37 + uVar42 + 8);
                local_2d0 = plVar37 + uVar25;
                plVar33 = plVar37;
              }
              else {
                *plVar12 = (long)(ppppuVar24 + 8);
                plVar12 = plVar12 + 1;
              }
            }
            piVar43 = local_2b8;
            lVar27 = lVar27 + 8;
          } while (lVar27 != 0x60);
          if (plVar33 != plVar12) {
            FUN_0702f630(&local_2f8,plVar33,plVar12,&local_68,local_2d4);
            local_298 = (undefined8 ***)0x646f632d74616863;
            ppvStack_290 = (void **)CONCAT62(ppvStack_290._2_6_,0x65);
            pppuStack_2a0 = (undefined8 ***)0x9;
            local_2a8 = (size_t ***)&local_298;
            puVar46 = (undefined8 *)FUN_07033360(&local_c8,&local_2a8);
            pvVar17 = (void *)*puVar46;
            lVar27 = puVar46[2];
            *puVar46 = local_2f8;
            puVar46[1] = pppuStack_2f0;
            puVar46[2] = CONCAT17(uStack_2e1,
                                  CONCAT16(uStack_2e2,
                                           CONCAT15(cStack_2e3,
                                                    CONCAT14(uStack_2e4,
                                                             CONCAT13(uStack_2e5,
                                                                      CONCAT21(uStack_2e7,local_2e8)
                                                                     )))));
            if (pvVar17 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
              operator_delete(pvVar17,lVar27 - (long)pvVar17);
            }
            if ((undefined8 ****)local_2a8 != &local_298) {
                    /* WARNING: Subroutine does not return */
              operator_delete(local_2a8,(long)local_298 + 1);
            }
          }
          local_238 = (int *)0x0;
          piStack_230 = (int *)0x0;
          local_228 = (int *)0x0;
          uVar42 = (long)local_100 - (long)local_2c8;
          if (uVar42 == 0) {
            local_238 = (int *)0x0;
            piVar14 = (int *)0x0;
            local_228 = (int *)0x0;
          }
          else {
            if (0x7ffffffffffffffc < uVar42) {
                    /* WARNING: Subroutine does not return */
              std::__throw_bad_array_new_length();
            }
            local_238 = operator_new(uVar42);
            piVar14 = (int *)((long)local_238 + uVar42);
            local_228 = piVar14;
            if (uVar42 < 5) {
              piVar43 = local_2b8;
              if (uVar42 == 4) {
                *local_238 = *local_2c8;
              }
            }
            else {
              piStack_230 = local_238;
              memmove(local_238,local_2c8,uVar42);
            }
          }
          lVar44 = local_120 - (long)local_128 >> 2;
          lVar27 = 0xbbb1;
          if (lVar44 < 0xbbb1) {
            lVar27 = lVar44;
          }
          piStack_230 = piVar14;
          FUN_070345e0(&local_238,piVar14,local_128,(void *)((long)local_128 + lVar27 * 4));
          local_1a8 = (long *)0x0;
          plStack_1a0 = (long *)0x0;
          local_198 = (long *)0x0;
          uVar25 = (ulong)local_2d4;
          if (uVar25 == 0) {
            pvVar17 = (void *)0x0;
            pvVar19 = (void *)0x0;
          }
          else {
            pvVar17 = operator_new(uVar25);
            pvVar19 = (void *)((long)pvVar17 + uVar25);
            memset(pvVar17,0,uVar25);
          }
          local_150 = (long)pvVar19 - (long)pvVar17;
          local_70 = uVar42 >> 2;
          local_80 = (long)piVar43 - (long)local_2c8;
          local_108 = (ulong)(((uint)(local_80 >> 2) & 0x3fffffff) + 1 & 7);
          lVar27 = 0;
          local_78 = pvVar19;
          do {
            pvVar19 = local_128;
            local_1e8 = (long *)(local_120 - (long)local_128 >> 2);
            plVar12 = *(long **)((long)&DAT_07408f38 + lVar27);
            if ((long)local_1e8 < (long)*(long **)((long)&DAT_07408f38 + lVar27)) {
              fprintf(_stderr,"draft-vocab: list %s: the base holds %zu ids, fewer than its %lld\n",
                      *(undefined8 *)((long)&PTR_DAT_07408f30 + lVar27));
              plVar12 = local_1e8;
            }
            local_1e8 = plVar12;
            plVar12 = *(long **)((long)&DAT_07408f40 + lVar27);
            local_1e0 = lVar27;
            if ((long)plVar12 < 1) {
              local_300 = (int *)0x0;
              piVar43 = (int *)0x0;
              local_318 = (int *)0x0;
              uVar35 = 0;
LAB_0702da19:
              lVar27 = local_1e0;
              pppsVar11 = (size_t ***)&local_298;
              FUN_070348f0(&local_238,piStack_230,local_318,piVar43);
              pcVar2 = *(char **)((long)&PTR_DAT_07408f30 + lVar27);
              local_2a8 = pppsVar11;
              if (pcVar2 == (char *)0x0) {
                std::__throw_logic_error("basic_string: construction from null is not valid");
LAB_0702e732:
                    /* WARNING: Subroutine does not return */
                std::__throw_length_error("basic_string::append");
              }
              pppuVar10 = (undefined8 ***)strlen(pcVar2);
              if ((undefined8 ***)0xf < pppuVar10) {
                if ((long)pppuVar10 < 0) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_length_error("basic_string::_M_create");
                }
                if ((long)((long)pppuVar10 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_bad_alloc();
                }
                pppsVar11 = operator_new((long)pppuVar10 + 1U);
                local_2a8 = pppsVar11;
                local_298 = pppuVar10;
              }
              if (pppuVar10 != (undefined8 ***)0x0) {
                if (pppuVar10 == (undefined8 ***)0x1) {
                  *(char *)pppsVar11 = *pcVar2;
                }
                else {
                  memcpy(pppsVar11,pcVar2,(size_t)pppuVar10);
                }
              }
              *(char *)((long)pppsVar11 + (long)pppuVar10) = '\0';
              plVar12 = plStack_1a0;
              local_288 = (long *)CONCAT44(uVar35,(int)local_1e8 + (int)local_70);
              local_280 = (undefined8 *****)
                          CONCAT44(local_280._4_4_,
                                   (int)((ulong)((long)piVar43 - (long)local_318) >> 2));
              pppuStack_2a0 = pppuVar10;
              if (plStack_1a0 == local_198) {
                uVar42 = (long)plStack_1a0 - (long)local_1a8;
                if (uVar42 == 0x7fffffffffffffe0) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_length_error("vector::_M_realloc_append");
                }
                uVar13 = ((long)uVar42 >> 4) * -0x5555555555555555;
                local_1e8 = local_1a8;
                uVar25 = uVar13;
                if (plStack_1a0 == local_1a8) {
                  uVar25 = 1;
                }
                uVar22 = uVar25 + uVar13;
                if (0x2aaaaaaaaaaaaa9 < uVar22) {
                  uVar22 = 0x2aaaaaaaaaaaaaa;
                }
                if (CARRY8(uVar25,uVar13)) {
                  uVar22 = 0x2aaaaaaaaaaaaaa;
                }
                local_160 = operator_new(uVar22 * 0x30);
                pppuVar10 = pppuStack_2a0;
                puVar46 = (undefined8 *)((long)local_160 + uVar42);
                puVar38 = (undefined1 *)((long)local_160 + uVar42 + 0x10);
                *(undefined1 **)((long)local_160 + uVar42) = puVar38;
                if ((undefined8 ****)local_2a8 == &local_298) {
                  memcpy(puVar38,&local_298,(long)pppuStack_2a0 + 1);
                }
                else {
                  *puVar46 = local_2a8;
                  puVar46[2] = local_298;
                }
                puVar46[1] = pppuVar10;
                pppuStack_2a0 = (undefined8 ***)0x0;
                local_298 = (undefined8 ***)((ulong)local_298 & 0xffffffffffffff00);
                *(undefined4 *)(puVar46 + 5) = local_280._0_4_;
                puVar46[4] = local_288;
                plVar37 = local_160;
                local_2a8 = (size_t ***)&local_298;
                if (plVar12 != local_1e8) {
                  plVar47 = local_160 + 2;
                  __src_00 = local_1e8 + 2;
                  do {
                    plVar37 = plVar47;
                    plVar37[-2] = (long)plVar37;
                    if (__src_00 == (long *)__src_00[-2]) {
                      lVar27 = __src_00[-1];
                      memcpy(plVar37,__src_00,lVar27 + 1);
                    }
                    else {
                      plVar37[-2] = __src_00[-2];
                      *plVar37 = *__src_00;
                      lVar27 = __src_00[-1];
                    }
                    plVar37[-1] = lVar27;
                    __src_00[-2] = (long)__src_00;
                    __src_00[-1] = 0;
                    *(undefined1 *)__src_00 = 0;
                    *(int *)(plVar37 + 3) = (int)__src_00[3];
                    plVar37[2] = __src_00[2];
                    plVar36 = __src_00 + 4;
                    plVar47 = plVar37 + 6;
                    __src_00 = __src_00 + 6;
                  } while (plVar36 != plVar12);
                  plVar37 = plVar37 + 4;
                }
                if (local_1e8 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
                  operator_delete(local_1e8,uVar42);
                }
                plStack_1a0 = plVar37 + 6;
                local_1a8 = local_160;
                local_198 = local_160 + uVar22 * 6;
                if ((undefined8 ****)local_2a8 != &local_298) {
                    /* WARNING: Subroutine does not return */
                  operator_delete(local_2a8,(long)local_298 + 1);
                }
              }
              else {
                *plStack_1a0 = (long)(plStack_1a0 + 2);
                if ((undefined8 ****)local_2a8 == &local_298) {
                  memcpy(plStack_1a0 + 2,&local_298,(long)pppuVar10 + 1);
                }
                else {
                  *plStack_1a0 = (long)local_2a8;
                  plStack_1a0[2] = (long)local_298;
                }
                plVar12[1] = (long)pppuVar10;
                pppuStack_2a0 = (undefined8 ***)0x0;
                local_298 = (undefined8 ***)((ulong)local_298 & 0xffffffffffffff00);
                *(undefined4 *)(plVar12 + 5) = local_280._0_4_;
                plVar12[4] = (long)local_288;
                plStack_1a0 = plVar12 + 6;
                local_2a8 = (size_t ***)&local_298;
              }
              bVar5 = true;
            }
            else {
              uStack_2e4 = 0x2d;
              local_2e8 = 99;
              uStack_2e7 = 0x6168;
              uStack_2e5 = 0x74;
              pppuStack_2f0 = (undefined8 ***)0x5;
              cStack_2e3 = '\0';
              pcVar2 = *(char **)((long)&PTR_DAT_07408f30 + lVar27);
              local_2f8 = (size_t ***)&local_2e8;
              sVar16 = strlen(pcVar2);
              if (local_158 < sVar16) goto LAB_0702e732;
              if (sVar16 < 0xb) {
                pppsVar11 = (size_t ***)&local_2e8;
                if (sVar16 != 0) {
                  if (sVar16 == 1) {
                    cStack_2e3 = *pcVar2;
                  }
                  else {
                    memcpy(&cStack_2e3,pcVar2,sVar16);
                  }
                }
              }
              else {
                std::__cxx11::string::_M_mutate((string *)&local_2f8,5,0,pcVar2,sVar16);
                pppsVar11 = local_2f8;
              }
              pppuVar10 = (undefined8 ***)(sVar16 + 5);
              *(char *)((long)pppsVar11 + (long)pppuVar10) = '\0';
              pppsVar11 = (size_t ***)&local_298;
              pppuStack_2f0 = pppuVar10;
              if (local_2f8 == (size_t ***)&local_2e8) {
                local_2a8 = pppsVar11;
                memcpy(pppsVar11,&local_2e8,sVar16 + 6);
                pppuStack_2a0 = pppuVar10;
                if (local_b8 != (undefined4 *)0x0) goto LAB_0702d5ad;
LAB_0702d94c:
                fprintf(_stderr,"draft-vocab: no rows of category %s (list %s)\n",pppsVar11);
                local_2bc = 1;
                bVar48 = true;
                local_318 = (int *)0x0;
                piVar43 = (int *)0x0;
                local_300 = (int *)0x0;
              }
              else {
                local_2a8 = local_2f8;
                local_298 = (undefined8 ***)
                            CONCAT17(uStack_2e1,
                                     CONCAT16(uStack_2e2,
                                              CONCAT15(cStack_2e3,
                                                       CONCAT14(uStack_2e4,
                                                                CONCAT13(uStack_2e5,
                                                                         CONCAT21(uStack_2e7,
                                                                                  local_2e8))))));
                pppsVar11 = local_2f8;
                pppuStack_2a0 = pppuVar10;
                if (local_b8 == (undefined4 *)0x0) goto LAB_0702d94c;
LAB_0702d5ad:
                puVar39 = local_b8;
                puVar31 = local_c0;
                pppuStack_2a0 = pppuVar10;
                do {
                  puVar32 = puVar31;
                  puVar29 = puVar39;
                  pppuVar3 = *(undefined8 ****)(puVar29 + 10);
                  pppuVar26 = pppuVar3;
                  if (pppuVar10 < pppuVar3) {
                    pppuVar26 = pppuVar10;
                  }
                  if ((pppuVar26 == (undefined8 ***)0x0) ||
                     (uVar9 = memcmp(*(void **)(puVar29 + 8),pppsVar11,(size_t)pppuVar26),
                     uVar9 == 0)) {
                    lVar27 = (long)pppuVar3 - (long)pppuVar10;
                    if (lVar27 < -0x7fffffff) {
                      lVar27 = -0x80000000;
                    }
                    if (0x7ffffffe < lVar27) {
                      lVar27 = 0x7fffffff;
                    }
                    uVar9 = (uint)lVar27;
                  }
                  puVar31 = puVar29;
                  if ((int)uVar9 < 0) {
                    puVar31 = puVar32;
                  }
                  puVar39 = *(undefined4 **)(puVar29 + (ulong)(uVar9 >> 0x1f) * 2 + 4);
                } while (*(undefined4 **)(puVar29 + (ulong)(uVar9 >> 0x1f) * 2 + 4) !=
                         (undefined4 *)0x0);
                if (puVar31 == local_c0) goto LAB_0702d94c;
                puVar39 = puVar29;
                if ((int)uVar9 < 0) {
                  puVar39 = puVar32;
                }
                pppuVar3 = *(undefined8 ****)(puVar39 + 10);
                pppuVar26 = pppuVar10;
                if (pppuVar3 < pppuVar10) {
                  pppuVar26 = pppuVar3;
                }
                if (pppuVar26 == (undefined8 ***)0x0) {
LAB_0702d679:
                  lVar27 = (long)pppuVar10 - (long)pppuVar3;
                  if (lVar27 < -0x7fffffff) {
                    lVar27 = -0x80000000;
                  }
                  if (0x7ffffffe < lVar27) {
                    lVar27 = 0x7fffffff;
                  }
                  iVar34 = (int)lVar27;
                }
                else {
                  if ((int)uVar9 < 0) {
                    puVar29 = puVar32;
                  }
                  iVar34 = memcmp(pppsVar11,*(void **)(puVar29 + 8),(size_t)pppuVar26);
                  if (iVar34 == 0) goto LAB_0702d679;
                }
                if (iVar34 < 0) goto LAB_0702d94c;
                if (pvVar17 != local_78) {
                  memset(pvVar17,0,local_150);
                }
                piVar43 = local_2c8;
                uVar42 = local_108;
                if (local_100 != local_2c8) {
                  for (; uVar42 != 0; uVar42 = uVar42 - 1) {
                    *(undefined1 *)((long)pvVar17 + (long)*piVar43) = 1;
                    piVar43 = piVar43 + 1;
                  }
                  if (0x1b < local_80) {
                    do {
                      *(undefined1 *)((long)pvVar17 + (long)*piVar43) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[1]) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[2]) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[3]) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[4]) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[5]) = 1;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[6]) = 1;
                      piVar14 = piVar43 + 7;
                      *(undefined1 *)((long)pvVar17 + (long)piVar43[7]) = 1;
                      piVar43 = piVar43 + 8;
                    } while (piVar14 != local_2b8);
                  }
                }
                if (0 < (long)local_1e8) {
                  uVar42 = (ulong)((uint)local_1e8 & 3);
                  if (local_1e8 < (long *)0x4) {
                    uVar25 = 0;
                  }
                  else {
                    uVar25 = 0;
                    do {
                      *(undefined1 *)((long)pvVar17 + (long)*(int *)((long)pvVar19 + uVar25 * 4)) =
                           1;
                      *(undefined1 *)
                       ((long)pvVar17 + (long)*(int *)((long)pvVar19 + uVar25 * 4 + 4)) = 1;
                      *(undefined1 *)
                       ((long)pvVar17 + (long)*(int *)((long)pvVar19 + uVar25 * 4 + 8)) = 1;
                      *(undefined1 *)
                       ((long)pvVar17 + (long)*(int *)((long)pvVar19 + uVar25 * 4 + 0xc)) = 1;
                      uVar25 = uVar25 + 4;
                    } while (((ulong)local_1e8 & 0x7ffffffffffffffc) != uVar25);
                    if (uVar42 == 0) goto LAB_0702d800;
                  }
                  uVar13 = 0;
                  do {
                    *(undefined1 *)
                     ((long)pvVar17 + (long)*(int *)((long)pvVar19 + uVar13 * 4 + uVar25 * 4)) = 1;
                    uVar13 = uVar13 + 1;
                  } while (uVar42 != uVar13);
                }
LAB_0702d800:
                if (*(long *)(puVar31 + 0x12) - *(long *)(puVar31 + 0x10) == 0) {
                  bVar48 = false;
                  local_318 = (int *)0x0;
                  piVar43 = (int *)0x0;
                  local_300 = (int *)0x0;
                }
                else {
                  plVar37 = (long *)(*(long *)(puVar31 + 0x12) - *(long *)(puVar31 + 0x10) >> 2);
                  if ((long)plVar12 <= (long)plVar37) {
                    plVar37 = plVar12;
                  }
                  plVar12 = (long *)0x0;
                  local_300 = (int *)0x0;
                  piVar43 = (int *)0x0;
                  local_318 = (int *)0x0;
                  local_160 = plVar37;
                  do {
                    lVar27 = *(long *)(puVar31 + 0x10);
                    iVar34 = *(int *)(lVar27 + (long)plVar12 * 4);
                    if (*(char *)((long)pvVar17 + (long)iVar34) == '\0') {
                      if (piVar43 == local_300) {
                        uVar42 = (long)local_300 - (long)local_318;
                        if (uVar42 == 0x7ffffffffffffffc) {
                    /* WARNING: Subroutine does not return */
                          std::__throw_length_error("vector::_M_realloc_append");
                        }
                        uVar13 = (long)uVar42 >> 2;
                        uVar22 = uVar13 + (uVar13 == 0);
                        uVar25 = uVar22 + uVar13;
                        if (0x1ffffffffffffffe < uVar25) {
                          uVar25 = 0x1fffffffffffffff;
                        }
                        uVar23 = 0x1fffffffffffffff;
                        if (!CARRY8(uVar22,uVar13)) {
                          uVar23 = uVar25;
                        }
                        piVar14 = operator_new(uVar23 * 4);
                        *(undefined4 *)((long)piVar14 + uVar42) =
                             *(undefined4 *)(lVar27 + (long)plVar12 * 4);
                        if (0 < (long)uVar42) {
                          memcpy(piVar14,local_318,uVar42);
                        }
                        if (local_318 != (int *)0x0) {
                    /* WARNING: Subroutine does not return */
                          operator_delete(local_318,uVar42);
                        }
                        piVar43 = (int *)((long)piVar14 + uVar42 + 4);
                        local_300 = piVar14 + uVar23;
                        plVar37 = local_160;
                        local_318 = piVar14;
                      }
                      else {
                        *piVar43 = iVar34;
                        piVar43 = piVar43 + 1;
                      }
                    }
                    plVar12 = (long *)((long)plVar12 + 1);
                  } while (plVar37 != plVar12);
                  bVar48 = false;
                }
              }
              if ((undefined8 ****)local_2a8 != &local_298) {
                    /* WARNING: Subroutine does not return */
                operator_delete(local_2a8,(long)local_298 + 1);
              }
              bVar5 = false;
              uVar35 = 0;
              if (!bVar48) {
                if (local_318 != piVar43) {
                  uVar35 = (undefined4)((ulong)((long)piStack_230 - (long)local_238) >> 2);
                }
                goto LAB_0702da19;
              }
            }
            if (local_318 != (int *)0x0) {
                    /* WARNING: Subroutine does not return */
              operator_delete(local_318,(long)local_300 - (long)local_318);
            }
            if (!bVar5) goto LAB_0702e34f;
            lVar27 = local_1e0 + 0x18;
          } while (lVar27 != 0x198);
          local_2f8 = (size_t ***)&local_2e8;
          local_2e8 = 0x48;
          uStack_2e7 = 0x4447;
          uStack_2e5 = 0x56;
          uStack_2e4 = 0x4f;
          cStack_2e3 = 'C';
          uStack_2e2 = 0x31;
          uStack_2e1 = 0;
          uStack_2e0 = 0;
          pppuStack_2f0 = (undefined8 ***)0x8;
          uVar42 = (ulong)local_2b8 >> 0x20;
          local_2b8 = (int *)CONCAT44((int)uVar42,2 - (uint)((int)local_168 == 0));
          FUN_0702fb50(&local_2f8);
          FUN_0702fb50(&local_2f8,local_2d4);
          FUN_0702fb50(&local_2f8,(ulong)((long)piStack_230 - (long)local_238) >> 2);
          plVar37 = plStack_1a0;
          plVar12 = local_1a8;
          local_1e0 = (long)plStack_1a0 - (long)local_1a8;
          local_158 = (local_1e0 >> 4) * -0x5555555555555555;
          FUN_0702fb50(&local_2f8);
          FUN_0702fb50(&local_2f8);
          FUN_0702fb50(&local_2f8);
          piVar43 = piStack_230;
          if (local_238 != piStack_230) {
            piVar14 = local_238;
            do {
              FUN_0702fb50(&local_2f8);
              piVar14 = piVar14 + 1;
            } while (piVar14 != piVar43);
          }
          if (plVar12 != plVar37) {
            plVar47 = plVar12;
            do {
              pppsVar11 = (size_t ***)&local_298;
              puVar38 = (undefined1 *)*plVar47;
              pppuVar10 = (undefined8 ***)plVar47[1];
              if ((undefined8 ***)0xf < pppuVar10) {
                local_2a8 = pppsVar11;
                if ((long)pppuVar10 < 0) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_length_error("basic_string::_M_create");
                }
                if ((long)((long)pppuVar10 + 1U) < 0) {
                    /* WARNING: Subroutine does not return */
                  std::__throw_bad_alloc();
                }
                pppsVar11 = operator_new((long)pppuVar10 + 1U);
                local_298 = pppuVar10;
              }
              local_2a8 = pppsVar11;
              if (pppuVar10 != (undefined8 ***)0x0) {
                if (pppuVar10 == (undefined8 ***)0x1) {
                  *(undefined1 *)pppsVar11 = *puVar38;
                }
                else {
                  memcpy(pppsVar11,puVar38,(size_t)pppuVar10);
                }
              }
              *(undefined1 *)((long)pppsVar11 + (long)pppuVar10) = 0;
              if (pppuVar10 < (undefined8 ***)0x10) {
                pppuStack_2a0 = pppuVar10;
                if (((undefined8 ****)local_2a8 == &local_298) || (local_298 < (undefined8 ***)0x10)
                   ) {
                  std::__cxx11::string::_M_mutate
                            ((string *)&local_2a8,(ulong)pppuVar10,0,(char *)0x0,
                             0x10U - (long)pppuVar10);
                }
                if (pppuVar10 == (undefined8 ***)0xf) {
                  *(undefined1 *)((long)local_2a8 + (long)pppuVar10) = 0;
                }
                else {
                  memset((undefined1 *)((long)local_2a8 + (long)pppuVar10),0,0x10U - (long)pppuVar10
                        );
                }
LAB_0702e03c:
                *(undefined1 *)(local_2a8 + 2) = 0;
              }
              else if (pppuVar10 != (undefined8 ***)0x10) goto LAB_0702e03c;
              pppuVar10 = pppuStack_2f0;
              pppuStack_2a0 = (undefined8 ***)0x10;
              if (((ulong)pppuStack_2f0 & 0xfffffffffffffff0) == 0x7ffffffffffffff0) {
                    /* WARNING: Subroutine does not return */
                std::__throw_length_error("basic_string::append");
              }
              if (local_2f8 == (size_t ***)&local_2e8) {
                if (pppuStack_2f0 + 2 < (undefined8 ***)0x10) goto LAB_0702e0ae;
LAB_0702e08e:
                std::__cxx11::string::_M_mutate
                          ((string *)&local_2f8,(ulong)pppuStack_2f0,0,(char *)local_2a8,0x10);
              }
              else {
                if ((undefined8 ***)
                    CONCAT17(uStack_2e1,
                             CONCAT16(uStack_2e2,
                                      CONCAT15(cStack_2e3,
                                               CONCAT14(uStack_2e4,
                                                        CONCAT13(uStack_2e5,
                                                                 CONCAT21(uStack_2e7,local_2e8))))))
                    < pppuStack_2f0 + 2) goto LAB_0702e08e;
LAB_0702e0ae:
                iVar34 = *(int *)((long)local_2a8 + 4);
                iVar8 = *(int *)(local_2a8 + 1);
                iVar4 = *(int *)((long)local_2a8 + 0xc);
                piVar43 = (int *)((long)local_2f8 + (long)pppuStack_2f0);
                *piVar43 = *(int *)local_2a8;
                piVar43[1] = iVar34;
                piVar43[2] = iVar8;
                piVar43[3] = iVar4;
              }
              pppuStack_2f0 = pppuVar10 + 2;
              *(char *)((long)local_2f8 + (long)pppuStack_2f0) = '\0';
              FUN_0702fb50((string *)&local_2f8,(int)plVar47[4]);
              FUN_0702fb50((string *)&local_2f8,*(undefined4 *)((long)plVar47 + 0x24));
              FUN_0702fb50((string *)&local_2f8);
              FUN_0702fb50((string *)&local_2f8);
              if ((undefined8 ****)local_2a8 != &local_298) {
                    /* WARNING: Subroutine does not return */
                operator_delete(local_2a8,(long)local_298 + 1);
              }
              plVar47 = plVar47 + 6;
            } while (plVar47 != plVar37);
          }
          pFVar15 = fopen(local_148,"wb");
          if (((pFVar15 == (FILE *)0x0) ||
              (pppuVar10 = (undefined8 ***)fwrite(local_2f8,1,(size_t)pppuStack_2f0,pFVar15),
              pppuVar10 != pppuStack_2f0)) || (iVar34 = fclose(pFVar15), iVar34 != 0)) {
            fprintf(_stderr,"draft-vocab: cannot write %s\n",local_148);
            if (local_2f8 != (size_t ***)&local_2e8) goto LAB_0702e342;
          }
          else {
            local_298 = (undefined8 ***)0x9b05688c510e527f;
            ppvStack_290 = (void **)0x5be0cd191f83d9ab;
            local_2a8 = (size_t ***)0xbb67ae856a09e667;
            pppuStack_2a0 = (undefined8 ***)0xa54ff53a3c6ef372;
            local_248 = (undefined8 ***)0x0;
            local_240 = pppuStack_2f0;
            pppuVar10 = pppuStack_2f0;
            pppsVar11 = local_2f8;
            if ((undefined8 ***)0x3f < pppuStack_2f0) {
              do {
                FUN_06feaf30(&local_2a8,pppsVar11);
                pppuVar10 = pppuVar10 + -8;
                pppsVar11 = pppsVar11 + 8;
              } while ((undefined8 ***)0x3f < pppuVar10);
            }
            if (pppuVar10 != (undefined8 ***)0x0) {
              memcpy(&local_288,pppsVar11,(size_t)pppuVar10);
              local_248 = pppuVar10;
            }
            pcVar2 = local_148;
            FUN_06fe87d0(local_50,&local_2a8);
            printf("{\"file\": \"%s\", \"sha256\": \"%s\", \"bytes\": %zu, \"version\": %u, \"vocab_id\": %u, \"npool\": %zu, \"base_seen\": %zu, \"rows_in\": %lld, \"dump_rows\": %lld, \"lists\": {"
                   ,pcVar2,local_50[0],pppuStack_2f0,(ulong)local_2b8 & 0xffffffff,local_168,
                   (long)piStack_230 - (long)local_238 >> 2,local_120 - (long)local_128 >> 2,
                   local_f0,local_f8);
            uVar42 = local_158;
            if (local_50[0] != local_40) {
                    /* WARNING: Subroutine does not return */
              operator_delete(local_50[0],local_40[0] + 1);
            }
            if ((plVar12 != plVar37) &&
               (printf("%s\"%s\": {\"rows\": %u, \"base_rows\": %u, \"extra_rows\": %u}",
                       &DAT_00136add,*plVar12,(ulong)(uint)((int)plVar12[5] + (int)plVar12[4])),
               local_1e0 != 0x30)) {
              lVar27 = uVar42 - 1;
              plVar12 = plVar12 + 0xb;
              do {
                printf("%s\"%s\": {\"rows\": %u, \"base_rows\": %u, \"extra_rows\": %u}",
                       &DAT_0012f77d,plVar12[-5],(ulong)(uint)((int)*plVar12 + (int)plVar12[-1]));
                plVar12 = plVar12 + 6;
                lVar27 = lVar27 + -1;
              } while (lVar27 != 0);
            }
            puts("}}");
            if (local_2f8 != (size_t ***)&local_2e8) {
LAB_0702e342:
                    /* WARNING: Subroutine does not return */
              operator_delete(local_2f8,
                              CONCAT17(uStack_2e1,
                                       CONCAT16(uStack_2e2,
                                                CONCAT15(cStack_2e3,
                                                         CONCAT14(uStack_2e4,
                                                                  CONCAT13(uStack_2e5,
                                                                           CONCAT21(uStack_2e7,
                                                                                    local_2e8))))))
                              + 1);
            }
          }
LAB_0702e34f:
          if (pvVar17 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(pvVar17,local_150);
          }
          if (local_1a8 != plStack_1a0) {
            plVar12 = local_1a8 + 2;
            do {
              if (plVar12 != (long *)plVar12[-2]) {
                    /* WARNING: Subroutine does not return */
                operator_delete((long *)plVar12[-2],*plVar12 + 1);
              }
              plVar37 = plVar12 + 4;
              plVar12 = plVar12 + 6;
            } while (plVar37 != plStack_1a0);
          }
          if (local_1a8 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(local_1a8,(long)local_198 - (long)local_1a8);
          }
          if (local_238 != (int *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(local_238,(long)local_228 - (long)local_238);
          }
          if (plVar33 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(plVar33,(long)local_2d0 - (long)plVar33);
          }
          FUN_07034c00(&local_c8,local_b8);
          if (local_128 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(local_128,local_118 - (long)local_128);
          }
joined_r0x0702e627:
          if (local_218 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
            operator_delete(local_218,(long)local_210 - (long)local_218);
          }
        }
        else {
          pFVar15 = fopen((char *)*local_188,"rb");
          if (pFVar15 == (FILE *)0x0) {
            fprintf(_stderr,"draft-vocab: cannot open %s\n",*plVar33);
          }
          else {
            local_2f8 = (size_t ***)((ulong)local_2f8 & 0xffffffffffff0000);
            sVar16 = fread(&local_2f8,1,2,pFVar15);
            if (((sVar16 != 2) || (local_2f8._0_1_ != (string)0x1f)) || (local_2f8._1_1_ != -0x75))
            {
              local_2b8 = piVar43;
              rewind(pFVar15);
              pvVar17 = operator_new(0x100000);
              memset(pvVar17,0,0x100000);
              local_200 = 0;
              *(undefined1 *)local_208 = 0;
              local_c8 = (undefined8 **)0x0;
              local_2a8 = &local_c8;
              pppuStack_2a0 = (undefined8 ***)&local_208;
              local_298 = (undefined8 ***)&local_e8;
              ppvStack_290 = &local_98;
              local_288 = plVar33;
              local_280 = &local_1d8;
              local_278 = &local_2d4;
              local_270 = &local_f0;
              local_268 = &local_f8;
              sVar16 = fread(pvVar17,1,0x100000,pFVar15);
              do {
                if (sVar16 == 0) {
                  fclose(pFVar15);
                  if (local_200 != 0) {
                    cVar7 = FUN_0702ec90(&local_2a8);
                    if (cVar7 == '\0') {
LAB_0702c75d:
                    /* WARNING: Subroutine does not return */
                      operator_delete(pvVar17,0x100000);
                    }
                    local_200 = 0;
                    *(undefined1 *)local_208 = 0;
                  }
                    /* WARNING: Subroutine does not return */
                  operator_delete(pvVar17,0x100000);
                }
                sVar45 = 0;
                do {
                  while (__n = local_200, __src = local_208,
                        cVar7 = *(char *)((long)pvVar17 + sVar45), cVar7 == '\n') {
                    cVar7 = FUN_0702ec90(&local_2a8);
                    if (cVar7 == '\0') {
                      fclose(pFVar15);
                      goto LAB_0702c75d;
                    }
                    local_200 = 0;
                    *(undefined1 *)local_208 = 0;
                    sVar45 = sVar45 + 1;
                    if (sVar16 == sVar45) goto LAB_0702c5c0;
                  }
                  uVar42 = local_200 + 1;
                  puVar18 = local_208;
                  uVar25 = local_1f8[0];
                  if (local_208 == local_1f8) {
                    uVar13 = 0xf;
                    if (0xf < uVar42) goto LAB_0702c6a3;
                  }
                  else {
                    uVar13 = local_1f8[0];
                    if (local_1f8[0] < uVar42) {
LAB_0702c6a3:
                      if ((long)uVar42 < 0) {
                    /* WARNING: Subroutine does not return */
                        std::__throw_length_error("basic_string::_M_create");
                      }
                      if (uVar13 < uVar42) {
                        uVar13 = uVar13 * 2;
                        uVar42 = local_200 + 1;
                        if ((local_200 + 1 < uVar13) &&
                           (uVar42 = uVar13, 0x7ffffffffffffffe < uVar13)) {
                          uVar42 = 0x7fffffffffffffff;
                        }
                      }
                      if ((long)(uVar42 + 1) < 0) {
                    /* WARNING: Subroutine does not return */
                        std::__throw_bad_alloc();
                      }
                      puVar18 = operator_new(uVar42 + 1);
                      if (__n != 0) {
                        if (__n == 1) {
                          *(char *)puVar18 = (char)*__src;
                        }
                        else {
                          memcpy(puVar18,__src,__n);
                        }
                      }
                      uVar25 = uVar42;
                      if (__src != local_1f8) {
                    /* WARNING: Subroutine does not return */
                        operator_delete(__src,local_1f8[0] + 1);
                      }
                    }
                  }
                  local_1f8[0] = uVar25;
                  local_208 = puVar18;
                  local_200 = __n + 1;
                  *(char *)((long)local_208 + __n) = cVar7;
                  *(undefined1 *)((long)local_208 + __n + 1) = 0;
                  sVar45 = sVar45 + 1;
                } while (sVar16 != sVar45);
LAB_0702c5c0:
                sVar16 = fread(pvVar17,1,0x100000,pFVar15);
              } while( true );
            }
            fprintf(_stderr,"draft-vocab: %s is gzip: gunzip it first\n",*plVar33);
            fclose(pFVar15);
          }
        }
        if (local_98 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
          operator_delete(local_98,local_88 - (long)local_98);
        }
        if (local_e8 != (size_t *)&local_d8) {
                    /* WARNING: Subroutine does not return */
          operator_delete(local_e8,CONCAT71(uStack_d7,local_d8) + 1);
        }
        if (local_208 != local_1f8) {
                    /* WARNING: Subroutine does not return */
          operator_delete(local_208,local_1f8[0] + 1);
        }
        FUN_07034c80(&local_1d8,local_1c8);
        if (local_2c8 != (int *)0x0) {
                    /* WARNING: Subroutine does not return */
          operator_delete(local_2c8,(long)local_170 - (long)local_2c8);
        }
                    /* WARNING: Subroutine does not return */
        operator_delete(local_2b0,local_110);
      }
      fprintf(_stderr,"draft-vocab: --added %lld:%lld is outside the vocabulary\n",lVar27,local_310)
      ;
      goto LAB_0702d2ef;
    }
  }
  fwrite("usage: halogen-tools draft-vocab OUT.lists ROWS.jsonl... [--vocab-id N] [--added FIRST:END] [--vocab V]\n  ROWS: JSON lines with \"cat\" and \"ids\" (a model\'s own replies; plain text, gunzip first)\n  --vocab-id N  write version 2 naming vocabulary N (1 = the 248,320-id Qwen3.8 / Qwen4 vocabulary);\n                default version 1 (no tag), what every engine before it reads\n  --added A:B   the added tokens [A, B) that lead every list (default 248044:248077)\n  --vocab V     the vocabulary size (default 248320)\n"
         ,0x1ff,1,_stderr);
LAB_0702d2ef:
  uVar35 = 2;
  if (local_188 != plStack_180) {
LAB_0702e50c:
    plVar33 = local_188 + 2;
    do {
      if (plVar33 != (long *)plVar33[-2]) {
                    /* WARNING: Subroutine does not return */
        operator_delete((long *)plVar33[-2],*plVar33 + 1);
      }
      plVar12 = plVar33 + 2;
      plVar33 = plVar33 + 4;
    } while (plVar12 != plStack_180);
  }
LAB_0702e54e:
  if (local_188 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_188,(long)local_178 - (long)local_188);
  }
  if (local_148 != &local_138) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_148,CONCAT71(uStack_137,local_138) + 1);
  }
  return uVar35;
  while (bVar48 = uVar42 != 1, uVar42 = uVar42 + 1 >> 1, bVar48) {
LAB_0702ccb0:
    pvVar17 = operator_new(uVar42 * 4,(nothrow_t *)&local_2a8);
    if (pvVar17 != (void *)0x0) {
      if (uVar25 != uVar42) goto LAB_0702cdc4;
      goto LAB_0702cce8;
    }
  }
LAB_0702ccd9:
  uVar42 = 0;
  pvVar17 = (void *)0x0;
  if (uVar25 == 0) {
LAB_0702cce8:
    puVar31 = puVar29 + uVar25;
    FUN_07031d70(puVar29,puVar31,pvVar17,p_Var1);
    FUN_07031d70(puVar31,puVar39,pvVar17,p_Var1);
    FUN_07032b90(puVar29,puVar31,puVar39,uVar25,(long)puVar39 - (long)puVar31 >> 2,pvVar17,p_Var1);
  }
  else {
LAB_0702cdc4:
    if (pvVar17 == (void *)0x0) {
      FUN_07031b00(puVar29,puVar39,p_Var1);
    }
    else {
      FUN_07031c90(puVar29,puVar39,pvVar17,uVar42,p_Var1);
    }
  }
                    /* WARNING: Subroutine does not return */
  operator_delete(pvVar17,uVar42 << 2);
}

