
undefined4 FUN_00252210(undefined8 *param_1)

{
  void *pvVar1;
  undefined8 uVar2;
  char cVar3;
  undefined4 uVar4;
  int *piVar5;
  long *plVar6;
  undefined8 *puVar7;
  void *pvVar8;
  undefined1 *local_e0;
  undefined8 local_d8;
  undefined1 local_d0;
  undefined7 uStack_cf;
  long *local_c0 [2];
  long local_b0;
  undefined2 local_a8;
  undefined4 local_a0;
  undefined1 local_9c;
  undefined1 *local_98;
  undefined8 local_90;
  undefined1 local_88;
  undefined7 uStack_87;
  void *local_78;
  void *pvStack_70;
  long lStack_68;
  undefined8 *puStack_60;
  undefined1 local_58 [16];
  
  local_9c = 0;
  local_a0 = 0;
  local_90 = 0;
  local_88 = 0;
  local_d8 = 0;
  local_d0 = 0;
  local_78 = (void *)0x0;
  pvStack_70 = (void *)0x0;
  lStack_68 = 0;
  puStack_60 = (undefined8 *)0x0;
  local_58 = (undefined1  [16])0x0;
  local_e0 = &local_d0;
  local_98 = &local_88;
  FUN_0023ab00(local_c0,*param_1,param_1[1],"/config.json");
  cVar3 = FUN_002520d0(local_c0,&local_a0,&local_e0);
  if (local_c0[0] != &local_b0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_c0[0],local_b0 + 1);
  }
  if (cVar3 != '\0') {
    piVar5 = (int *)FUN_00232290(&local_a0);
    local_b0 = 0x79745f6c65646f6d;
    local_a8 = 0x6570;
    if (*piVar5 == 5) {
      for (plVar6 = *(long **)(piVar5 + 0x10); plVar6 != *(long **)(piVar5 + 0x12);
          plVar6 = plVar6 + 0xf) {
        if (((plVar6[1] == 10) && (*(long *)*plVar6 == 0x79745f6c65646f6d)) &&
           ((short)((long *)*plVar6)[1] == 0x6570)) {
          if ((int)plVar6[4] == 3) {
            uVar4 = FUN_001a1530(plVar6 + 5,"lfm3");
            goto LAB_002522db;
          }
          break;
        }
      }
    }
  }
  uVar4 = 0;
LAB_002522db:
  if (local_e0 != &local_d0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_e0,CONCAT71(uStack_cf,local_d0) + 1);
  }
  uVar2 = local_58._0_8_;
  pvVar1 = pvStack_70;
  for (puVar7 = puStack_60; pvStack_70 = pvVar1, (undefined8 *)uVar2 != puVar7;
      puVar7 = puVar7 + 0xf) {
    FUN_00234b80(puVar7 + 4);
    if ((undefined8 *)*puVar7 != puVar7 + 2) {
                    /* WARNING: Subroutine does not return */
      operator_delete((undefined8 *)*puVar7,puVar7[2] + 1);
    }
    pvVar1 = pvStack_70;
  }
  if (puStack_60 != (undefined8 *)0x0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(puStack_60,local_58._8_8_ - (long)puStack_60);
  }
  puStack_60 = (undefined8 *)0x0;
  for (pvVar8 = local_78; pvVar1 != pvVar8; pvVar8 = (void *)((long)pvVar8 + 0x58)) {
    FUN_00234b80(pvVar8);
  }
  if (local_78 != (void *)0x0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_78,lStack_68 - (long)local_78);
  }
  if (local_98 != &local_88) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_98,CONCAT71(uStack_87,local_88) + 1);
  }
  return uVar4;
}

