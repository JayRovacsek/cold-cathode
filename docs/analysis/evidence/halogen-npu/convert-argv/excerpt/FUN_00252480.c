
undefined4 FUN_00252480(undefined8 *param_1)

{
  void *pvVar1;
  undefined8 uVar2;
  char cVar3;
  undefined4 uVar4;
  long *plVar5;
  void *pvVar6;
  undefined1 *local_e0;
  undefined8 local_d8;
  undefined1 local_d0;
  undefined7 uStack_cf;
  undefined7 *local_c0 [2];
  undefined7 local_b0;
  undefined4 uStack_a9;
  int local_a0;
  undefined1 local_9c;
  undefined1 *local_98;
  undefined8 local_90;
  undefined1 local_88;
  undefined7 uStack_87;
  void *local_78;
  void *pvStack_70;
  long lStack_68;
  long *plStack_60;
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
  plStack_60 = (long *)0x0;
  local_58 = (undefined1  [16])0x0;
  local_e0 = &local_d0;
  local_98 = &local_88;
  FUN_0023ab00(local_c0,*param_1,param_1[1],"/model_index.json");
  cVar3 = FUN_002520d0(local_c0,&local_a0,&local_e0);
  if (local_c0[0] != &local_b0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_c0[0],CONCAT17((undefined1)uStack_a9,local_b0) + 1);
  }
  if (cVar3 != '\0') {
    local_b0 = 0x5f7373616c635f;
    uStack_a9 = 0x656d616e;
    if (local_a0 == 5) {
      for (plVar5 = plStack_60; plVar5 != (long *)local_58._0_8_; plVar5 = plVar5 + 0xf) {
        if (((plVar5[1] == 0xb) && (*(long *)*plVar5 == 0x6e5f7373616c635f)) &&
           (*(int *)(*plVar5 + 7) == 0x656d616e)) {
          if ((int)plVar5[4] == 3) {
            uVar4 = FUN_001a1530(plVar5 + 5,"Flux2KleinPipeline");
            goto LAB_0025254b;
          }
          break;
        }
      }
    }
  }
  uVar4 = 0;
LAB_0025254b:
  if (local_e0 != &local_d0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(local_e0,CONCAT71(uStack_cf,local_d0) + 1);
  }
  uVar2 = local_58._0_8_;
  pvVar1 = pvStack_70;
  for (plVar5 = plStack_60; pvStack_70 = pvVar1, (long *)uVar2 != plVar5; plVar5 = plVar5 + 0xf) {
    FUN_00234b80(plVar5 + 4);
    if ((long *)*plVar5 != plVar5 + 2) {
                    /* WARNING: Subroutine does not return */
      operator_delete((long *)*plVar5,plVar5[2] + 1);
    }
    pvVar1 = pvStack_70;
  }
  if (plStack_60 != (long *)0x0) {
                    /* WARNING: Subroutine does not return */
    operator_delete(plStack_60,local_58._8_8_ - (long)plStack_60);
  }
  plStack_60 = (long *)0x0;
  for (pvVar6 = local_78; pvVar1 != pvVar6; pvVar6 = (void *)((long)pvVar6 + 0x58)) {
    FUN_00234b80(pvVar6);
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

