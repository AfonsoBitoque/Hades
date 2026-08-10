// AUTO-GENERATED JUMP TABLE — 0 ciclos de covardia

pub type JumpFn = fn(&mut SchedulerContext) -> u32;

#[inline(never)]
pub fn jump_state_0(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(0);
    ctx.phase = (ctx.phase + 0) & 0xFF;
    606
}

#[inline(never)]
pub fn jump_state_1(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 1 as u8;
    125
}

#[inline(never)]
pub fn jump_state_2(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[2 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    844
}

#[inline(never)]
pub fn jump_state_3(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 3 as f64 * 0.001;
    363
}

#[inline(never)]
pub fn jump_state_4(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(28 as i64);
    1082
}

#[inline(never)]
pub fn jump_state_5(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(6);
    601
}

#[inline(never)]
pub fn jump_state_6(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 6));
    120
}

#[inline(never)]
pub fn jump_state_7(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(7);
    ctx.phase = (ctx.phase + 21) & 0xFF;
    839
}

#[inline(never)]
pub fn jump_state_8(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 8 as u8;
    358
}

#[inline(never)]
pub fn jump_state_9(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[9 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1077
}

#[inline(never)]
pub fn jump_state_10(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 10 as f64 * 0.001;
    596
}

#[inline(never)]
pub fn jump_state_11(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(77 as i64);
    115
}

#[inline(never)]
pub fn jump_state_12(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(13);
    834
}

#[inline(never)]
pub fn jump_state_13(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 13));
    353
}

#[inline(never)]
pub fn jump_state_14(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(14);
    ctx.phase = (ctx.phase + 42) & 0xFF;
    1072
}

#[inline(never)]
pub fn jump_state_15(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 15 as u8;
    591
}

#[inline(never)]
pub fn jump_state_16(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[16 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    110
}

#[inline(never)]
pub fn jump_state_17(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 17 as f64 * 0.001;
    829
}

#[inline(never)]
pub fn jump_state_18(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(126 as i64);
    348
}

#[inline(never)]
pub fn jump_state_19(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(20);
    1067
}

#[inline(never)]
pub fn jump_state_20(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 20));
    586
}

#[inline(never)]
pub fn jump_state_21(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(21);
    ctx.phase = (ctx.phase + 63) & 0xFF;
    105
}

#[inline(never)]
pub fn jump_state_22(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 22 as u8;
    824
}

#[inline(never)]
pub fn jump_state_23(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[23 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    343
}

#[inline(never)]
pub fn jump_state_24(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 24 as f64 * 0.001;
    1062
}

#[inline(never)]
pub fn jump_state_25(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(175 as i64);
    581
}

#[inline(never)]
pub fn jump_state_26(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(27);
    100
}

#[inline(never)]
pub fn jump_state_27(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 27));
    819
}

#[inline(never)]
pub fn jump_state_28(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(28);
    ctx.phase = (ctx.phase + 84) & 0xFF;
    338
}

#[inline(never)]
pub fn jump_state_29(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 29 as u8;
    1057
}

#[inline(never)]
pub fn jump_state_30(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[30 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    576
}

#[inline(never)]
pub fn jump_state_31(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 31 as f64 * 0.001;
    95
}

#[inline(never)]
pub fn jump_state_32(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(224 as i64);
    814
}

#[inline(never)]
pub fn jump_state_33(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(34);
    333
}

#[inline(never)]
pub fn jump_state_34(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 34));
    1052
}

#[inline(never)]
pub fn jump_state_35(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(35);
    ctx.phase = (ctx.phase + 105) & 0xFF;
    571
}

#[inline(never)]
pub fn jump_state_36(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 36 as u8;
    90
}

#[inline(never)]
pub fn jump_state_37(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[37 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    809
}

#[inline(never)]
pub fn jump_state_38(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 38 as f64 * 0.001;
    328
}

#[inline(never)]
pub fn jump_state_39(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(273 as i64);
    1047
}

#[inline(never)]
pub fn jump_state_40(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(41);
    566
}

#[inline(never)]
pub fn jump_state_41(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 41));
    85
}

#[inline(never)]
pub fn jump_state_42(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(42);
    ctx.phase = (ctx.phase + 126) & 0xFF;
    804
}

#[inline(never)]
pub fn jump_state_43(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 43 as u8;
    323
}

#[inline(never)]
pub fn jump_state_44(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[44 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1042
}

#[inline(never)]
pub fn jump_state_45(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 45 as f64 * 0.001;
    561
}

#[inline(never)]
pub fn jump_state_46(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(322 as i64);
    80
}

#[inline(never)]
pub fn jump_state_47(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(48);
    799
}

#[inline(never)]
pub fn jump_state_48(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 48));
    318
}

#[inline(never)]
pub fn jump_state_49(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(49);
    ctx.phase = (ctx.phase + 19) & 0xFF;
    1037
}

#[inline(never)]
pub fn jump_state_50(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 50 as u8;
    556
}

#[inline(never)]
pub fn jump_state_51(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[51 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    75
}

#[inline(never)]
pub fn jump_state_52(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 52 as f64 * 0.001;
    794
}

#[inline(never)]
pub fn jump_state_53(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(371 as i64);
    313
}

#[inline(never)]
pub fn jump_state_54(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(55);
    1032
}

#[inline(never)]
pub fn jump_state_55(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 55));
    551
}

#[inline(never)]
pub fn jump_state_56(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(56);
    ctx.phase = (ctx.phase + 40) & 0xFF;
    70
}

#[inline(never)]
pub fn jump_state_57(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 57 as u8;
    789
}

#[inline(never)]
pub fn jump_state_58(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[58 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    308
}

#[inline(never)]
pub fn jump_state_59(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 59 as f64 * 0.001;
    1027
}

#[inline(never)]
pub fn jump_state_60(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(420 as i64);
    546
}

#[inline(never)]
pub fn jump_state_61(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(62);
    65
}

#[inline(never)]
pub fn jump_state_62(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 62));
    784
}

#[inline(never)]
pub fn jump_state_63(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(63);
    ctx.phase = (ctx.phase + 61) & 0xFF;
    303
}

#[inline(never)]
pub fn jump_state_64(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 64 as u8;
    1022
}

#[inline(never)]
pub fn jump_state_65(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[65 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    541
}

#[inline(never)]
pub fn jump_state_66(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 66 as f64 * 0.001;
    60
}

#[inline(never)]
pub fn jump_state_67(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(469 as i64);
    779
}

#[inline(never)]
pub fn jump_state_68(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(69);
    298
}

#[inline(never)]
pub fn jump_state_69(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 69));
    1017
}

#[inline(never)]
pub fn jump_state_70(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(70);
    ctx.phase = (ctx.phase + 82) & 0xFF;
    536
}

#[inline(never)]
pub fn jump_state_71(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 71 as u8;
    55
}

#[inline(never)]
pub fn jump_state_72(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[72 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    774
}

#[inline(never)]
pub fn jump_state_73(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 73 as f64 * 0.001;
    293
}

#[inline(never)]
pub fn jump_state_74(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(518 as i64);
    1012
}

#[inline(never)]
pub fn jump_state_75(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(76);
    531
}

#[inline(never)]
pub fn jump_state_76(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 76));
    50
}

#[inline(never)]
pub fn jump_state_77(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(77);
    ctx.phase = (ctx.phase + 103) & 0xFF;
    769
}

#[inline(never)]
pub fn jump_state_78(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 78 as u8;
    288
}

#[inline(never)]
pub fn jump_state_79(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[79 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1007
}

#[inline(never)]
pub fn jump_state_80(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 80 as f64 * 0.001;
    526
}

#[inline(never)]
pub fn jump_state_81(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(567 as i64);
    45
}

#[inline(never)]
pub fn jump_state_82(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(83);
    764
}

#[inline(never)]
pub fn jump_state_83(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 83));
    283
}

#[inline(never)]
pub fn jump_state_84(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(84);
    ctx.phase = (ctx.phase + 124) & 0xFF;
    1002
}

#[inline(never)]
pub fn jump_state_85(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 85 as u8;
    521
}

#[inline(never)]
pub fn jump_state_86(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[86 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    40
}

#[inline(never)]
pub fn jump_state_87(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 87 as f64 * 0.001;
    759
}

#[inline(never)]
pub fn jump_state_88(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(616 as i64);
    278
}

#[inline(never)]
pub fn jump_state_89(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(90);
    997
}

#[inline(never)]
pub fn jump_state_90(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 90));
    516
}

#[inline(never)]
pub fn jump_state_91(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(91);
    ctx.phase = (ctx.phase + 17) & 0xFF;
    35
}

#[inline(never)]
pub fn jump_state_92(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 92 as u8;
    754
}

#[inline(never)]
pub fn jump_state_93(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[93 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    273
}

#[inline(never)]
pub fn jump_state_94(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 94 as f64 * 0.001;
    992
}

#[inline(never)]
pub fn jump_state_95(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(665 as i64);
    511
}

#[inline(never)]
pub fn jump_state_96(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(97);
    30
}

#[inline(never)]
pub fn jump_state_97(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 97));
    749
}

#[inline(never)]
pub fn jump_state_98(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(98);
    ctx.phase = (ctx.phase + 38) & 0xFF;
    268
}

#[inline(never)]
pub fn jump_state_99(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 99 as u8;
    987
}

#[inline(never)]
pub fn jump_state_100(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[100 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    506
}

#[inline(never)]
pub fn jump_state_101(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 1 as f64 * 0.001;
    25
}

#[inline(never)]
pub fn jump_state_102(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(714 as i64);
    744
}

#[inline(never)]
pub fn jump_state_103(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(104);
    263
}

#[inline(never)]
pub fn jump_state_104(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 104));
    982
}

#[inline(never)]
pub fn jump_state_105(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(105);
    ctx.phase = (ctx.phase + 59) & 0xFF;
    501
}

#[inline(never)]
pub fn jump_state_106(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 106 as u8;
    20
}

#[inline(never)]
pub fn jump_state_107(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[107 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    739
}

#[inline(never)]
pub fn jump_state_108(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 8 as f64 * 0.001;
    258
}

#[inline(never)]
pub fn jump_state_109(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(763 as i64);
    977
}

#[inline(never)]
pub fn jump_state_110(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(111);
    496
}

#[inline(never)]
pub fn jump_state_111(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 111));
    15
}

#[inline(never)]
pub fn jump_state_112(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(112);
    ctx.phase = (ctx.phase + 80) & 0xFF;
    734
}

#[inline(never)]
pub fn jump_state_113(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 113 as u8;
    253
}

#[inline(never)]
pub fn jump_state_114(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[114 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    972
}

#[inline(never)]
pub fn jump_state_115(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 15 as f64 * 0.001;
    491
}

#[inline(never)]
pub fn jump_state_116(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(812 as i64);
    10
}

#[inline(never)]
pub fn jump_state_117(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(118);
    729
}

#[inline(never)]
pub fn jump_state_118(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 118));
    248
}

#[inline(never)]
pub fn jump_state_119(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(119);
    ctx.phase = (ctx.phase + 101) & 0xFF;
    967
}

#[inline(never)]
pub fn jump_state_120(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(28);
    ctx.phase ^= 120 as u8;
    486
}

#[inline(never)]
pub fn jump_state_121(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[121 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    5
}

#[inline(never)]
pub fn jump_state_122(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 22 as f64 * 0.001;
    724
}

#[inline(never)]
pub fn jump_state_123(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(861 as i64);
    243
}

#[inline(never)]
pub fn jump_state_124(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(125);
    962
}

#[inline(never)]
pub fn jump_state_125(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 125));
    481
}

#[inline(never)]
pub fn jump_state_126(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(126);
    ctx.phase = (ctx.phase + 122) & 0xFF;
    0
}

#[inline(never)]
pub fn jump_state_127(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(4);
    ctx.phase ^= 127 as u8;
    719
}

#[inline(never)]
pub fn jump_state_128(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[128 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    238
}

#[inline(never)]
pub fn jump_state_129(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 29 as f64 * 0.001;
    957
}

#[inline(never)]
pub fn jump_state_130(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(910 as i64);
    476
}

#[inline(never)]
pub fn jump_state_131(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(132);
    1195
}

#[inline(never)]
pub fn jump_state_132(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 132));
    714
}

#[inline(never)]
pub fn jump_state_133(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(133);
    ctx.phase = (ctx.phase + 15) & 0xFF;
    233
}

#[inline(never)]
pub fn jump_state_134(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(11);
    ctx.phase ^= 134 as u8;
    952
}

#[inline(never)]
pub fn jump_state_135(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[135 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    471
}

#[inline(never)]
pub fn jump_state_136(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 36 as f64 * 0.001;
    1190
}

#[inline(never)]
pub fn jump_state_137(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(959 as i64);
    709
}

#[inline(never)]
pub fn jump_state_138(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(139);
    228
}

#[inline(never)]
pub fn jump_state_139(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 139));
    947
}

#[inline(never)]
pub fn jump_state_140(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(140);
    ctx.phase = (ctx.phase + 36) & 0xFF;
    466
}

#[inline(never)]
pub fn jump_state_141(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(18);
    ctx.phase ^= 141 as u8;
    1185
}

#[inline(never)]
pub fn jump_state_142(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[142 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    704
}

#[inline(never)]
pub fn jump_state_143(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 43 as f64 * 0.001;
    223
}

#[inline(never)]
pub fn jump_state_144(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1008 as i64);
    942
}

#[inline(never)]
pub fn jump_state_145(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(146);
    461
}

#[inline(never)]
pub fn jump_state_146(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 146));
    1180
}

#[inline(never)]
pub fn jump_state_147(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(147);
    ctx.phase = (ctx.phase + 57) & 0xFF;
    699
}

#[inline(never)]
pub fn jump_state_148(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(25);
    ctx.phase ^= 148 as u8;
    218
}

#[inline(never)]
pub fn jump_state_149(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[149 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    937
}

#[inline(never)]
pub fn jump_state_150(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 50 as f64 * 0.001;
    456
}

#[inline(never)]
pub fn jump_state_151(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1057 as i64);
    1175
}

#[inline(never)]
pub fn jump_state_152(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(153);
    694
}

#[inline(never)]
pub fn jump_state_153(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 153));
    213
}

#[inline(never)]
pub fn jump_state_154(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(154);
    ctx.phase = (ctx.phase + 78) & 0xFF;
    932
}

#[inline(never)]
pub fn jump_state_155(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(1);
    ctx.phase ^= 155 as u8;
    451
}

#[inline(never)]
pub fn jump_state_156(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[156 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1170
}

#[inline(never)]
pub fn jump_state_157(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 57 as f64 * 0.001;
    689
}

#[inline(never)]
pub fn jump_state_158(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1106 as i64);
    208
}

#[inline(never)]
pub fn jump_state_159(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(160);
    927
}

#[inline(never)]
pub fn jump_state_160(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 160));
    446
}

#[inline(never)]
pub fn jump_state_161(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(161);
    ctx.phase = (ctx.phase + 99) & 0xFF;
    1165
}

#[inline(never)]
pub fn jump_state_162(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(8);
    ctx.phase ^= 162 as u8;
    684
}

#[inline(never)]
pub fn jump_state_163(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[163 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    203
}

#[inline(never)]
pub fn jump_state_164(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 64 as f64 * 0.001;
    922
}

#[inline(never)]
pub fn jump_state_165(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1155 as i64);
    441
}

#[inline(never)]
pub fn jump_state_166(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(167);
    1160
}

#[inline(never)]
pub fn jump_state_167(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 167));
    679
}

#[inline(never)]
pub fn jump_state_168(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(168);
    ctx.phase = (ctx.phase + 120) & 0xFF;
    198
}

#[inline(never)]
pub fn jump_state_169(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(15);
    ctx.phase ^= 169 as u8;
    917
}

#[inline(never)]
pub fn jump_state_170(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[170 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    436
}

#[inline(never)]
pub fn jump_state_171(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 71 as f64 * 0.001;
    1155
}

#[inline(never)]
pub fn jump_state_172(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1204 as i64);
    674
}

#[inline(never)]
pub fn jump_state_173(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(174);
    193
}

#[inline(never)]
pub fn jump_state_174(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 174));
    912
}

#[inline(never)]
pub fn jump_state_175(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(175);
    ctx.phase = (ctx.phase + 13) & 0xFF;
    431
}

#[inline(never)]
pub fn jump_state_176(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(22);
    ctx.phase ^= 176 as u8;
    1150
}

#[inline(never)]
pub fn jump_state_177(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[177 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    669
}

#[inline(never)]
pub fn jump_state_178(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 78 as f64 * 0.001;
    188
}

#[inline(never)]
pub fn jump_state_179(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1253 as i64);
    907
}

#[inline(never)]
pub fn jump_state_180(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(181);
    426
}

#[inline(never)]
pub fn jump_state_181(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 181));
    1145
}

#[inline(never)]
pub fn jump_state_182(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(182);
    ctx.phase = (ctx.phase + 34) & 0xFF;
    664
}

#[inline(never)]
pub fn jump_state_183(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(29);
    ctx.phase ^= 183 as u8;
    183
}

#[inline(never)]
pub fn jump_state_184(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[184 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    902
}

#[inline(never)]
pub fn jump_state_185(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 85 as f64 * 0.001;
    421
}

#[inline(never)]
pub fn jump_state_186(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1302 as i64);
    1140
}

#[inline(never)]
pub fn jump_state_187(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(188);
    659
}

#[inline(never)]
pub fn jump_state_188(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 188));
    178
}

#[inline(never)]
pub fn jump_state_189(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(189);
    ctx.phase = (ctx.phase + 55) & 0xFF;
    897
}

#[inline(never)]
pub fn jump_state_190(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(5);
    ctx.phase ^= 190 as u8;
    416
}

#[inline(never)]
pub fn jump_state_191(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[191 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1135
}

#[inline(never)]
pub fn jump_state_192(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 92 as f64 * 0.001;
    654
}

#[inline(never)]
pub fn jump_state_193(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1351 as i64);
    173
}

#[inline(never)]
pub fn jump_state_194(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(195);
    892
}

#[inline(never)]
pub fn jump_state_195(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 195));
    411
}

#[inline(never)]
pub fn jump_state_196(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(196);
    ctx.phase = (ctx.phase + 76) & 0xFF;
    1130
}

#[inline(never)]
pub fn jump_state_197(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(12);
    ctx.phase ^= 197 as u8;
    649
}

#[inline(never)]
pub fn jump_state_198(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[198 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    168
}

#[inline(never)]
pub fn jump_state_199(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 99 as f64 * 0.001;
    887
}

#[inline(never)]
pub fn jump_state_200(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1400 as i64);
    406
}

#[inline(never)]
pub fn jump_state_201(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(202);
    1125
}

#[inline(never)]
pub fn jump_state_202(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 202));
    644
}

#[inline(never)]
pub fn jump_state_203(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(203);
    ctx.phase = (ctx.phase + 97) & 0xFF;
    163
}

#[inline(never)]
pub fn jump_state_204(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(19);
    ctx.phase ^= 204 as u8;
    882
}

#[inline(never)]
pub fn jump_state_205(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[205 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    401
}

#[inline(never)]
pub fn jump_state_206(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 6 as f64 * 0.001;
    1120
}

#[inline(never)]
pub fn jump_state_207(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1449 as i64);
    639
}

#[inline(never)]
pub fn jump_state_208(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(209);
    158
}

#[inline(never)]
pub fn jump_state_209(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 209));
    877
}

#[inline(never)]
pub fn jump_state_210(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(210);
    ctx.phase = (ctx.phase + 118) & 0xFF;
    396
}

#[inline(never)]
pub fn jump_state_211(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(26);
    ctx.phase ^= 211 as u8;
    1115
}

#[inline(never)]
pub fn jump_state_212(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[212 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    634
}

#[inline(never)]
pub fn jump_state_213(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 13 as f64 * 0.001;
    153
}

#[inline(never)]
pub fn jump_state_214(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1498 as i64);
    872
}

#[inline(never)]
pub fn jump_state_215(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(216);
    391
}

#[inline(never)]
pub fn jump_state_216(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 216));
    1110
}

#[inline(never)]
pub fn jump_state_217(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(217);
    ctx.phase = (ctx.phase + 11) & 0xFF;
    629
}

#[inline(never)]
pub fn jump_state_218(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 218 as u8;
    148
}

#[inline(never)]
pub fn jump_state_219(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[219 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    867
}

#[inline(never)]
pub fn jump_state_220(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 20 as f64 * 0.001;
    386
}

#[inline(never)]
pub fn jump_state_221(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1547 as i64);
    1105
}

#[inline(never)]
pub fn jump_state_222(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(223);
    624
}

#[inline(never)]
pub fn jump_state_223(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 223));
    143
}

#[inline(never)]
pub fn jump_state_224(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(224);
    ctx.phase = (ctx.phase + 32) & 0xFF;
    862
}

#[inline(never)]
pub fn jump_state_225(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 225 as u8;
    381
}

#[inline(never)]
pub fn jump_state_226(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[226 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1100
}

#[inline(never)]
pub fn jump_state_227(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 27 as f64 * 0.001;
    619
}

#[inline(never)]
pub fn jump_state_228(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1596 as i64);
    138
}

#[inline(never)]
pub fn jump_state_229(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(230);
    857
}

#[inline(never)]
pub fn jump_state_230(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 230));
    376
}

#[inline(never)]
pub fn jump_state_231(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(231);
    ctx.phase = (ctx.phase + 53) & 0xFF;
    1095
}

#[inline(never)]
pub fn jump_state_232(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 232 as u8;
    614
}

#[inline(never)]
pub fn jump_state_233(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[233 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    133
}

#[inline(never)]
pub fn jump_state_234(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 34 as f64 * 0.001;
    852
}

#[inline(never)]
pub fn jump_state_235(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1645 as i64);
    371
}

#[inline(never)]
pub fn jump_state_236(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(237);
    1090
}

#[inline(never)]
pub fn jump_state_237(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 237));
    609
}

#[inline(never)]
pub fn jump_state_238(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(238);
    ctx.phase = (ctx.phase + 74) & 0xFF;
    128
}

#[inline(never)]
pub fn jump_state_239(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 239 as u8;
    847
}

#[inline(never)]
pub fn jump_state_240(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[240 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    366
}

#[inline(never)]
pub fn jump_state_241(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 41 as f64 * 0.001;
    1085
}

#[inline(never)]
pub fn jump_state_242(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1694 as i64);
    604
}

#[inline(never)]
pub fn jump_state_243(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(244);
    123
}

#[inline(never)]
pub fn jump_state_244(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 244));
    842
}

#[inline(never)]
pub fn jump_state_245(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(245);
    ctx.phase = (ctx.phase + 95) & 0xFF;
    361
}

#[inline(never)]
pub fn jump_state_246(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 246 as u8;
    1080
}

#[inline(never)]
pub fn jump_state_247(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[247 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    599
}

#[inline(never)]
pub fn jump_state_248(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 48 as f64 * 0.001;
    118
}

#[inline(never)]
pub fn jump_state_249(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1743 as i64);
    837
}

#[inline(never)]
pub fn jump_state_250(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(251);
    356
}

#[inline(never)]
pub fn jump_state_251(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 251));
    1075
}

#[inline(never)]
pub fn jump_state_252(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(252);
    ctx.phase = (ctx.phase + 116) & 0xFF;
    594
}

#[inline(never)]
pub fn jump_state_253(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 253 as u8;
    113
}

#[inline(never)]
pub fn jump_state_254(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[254 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    832
}

#[inline(never)]
pub fn jump_state_255(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 55 as f64 * 0.001;
    351
}

#[inline(never)]
pub fn jump_state_256(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1792 as i64);
    1070
}

#[inline(never)]
pub fn jump_state_257(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(258);
    589
}

#[inline(never)]
pub fn jump_state_258(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 258));
    108
}

#[inline(never)]
pub fn jump_state_259(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(3);
    ctx.phase = (ctx.phase + 9) & 0xFF;
    827
}

#[inline(never)]
pub fn jump_state_260(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 4 as u8;
    346
}

#[inline(never)]
pub fn jump_state_261(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[261 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1065
}

#[inline(never)]
pub fn jump_state_262(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 62 as f64 * 0.001;
    584
}

#[inline(never)]
pub fn jump_state_263(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1841 as i64);
    103
}

#[inline(never)]
pub fn jump_state_264(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(265);
    822
}

#[inline(never)]
pub fn jump_state_265(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 265));
    341
}

#[inline(never)]
pub fn jump_state_266(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(10);
    ctx.phase = (ctx.phase + 30) & 0xFF;
    1060
}

#[inline(never)]
pub fn jump_state_267(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 11 as u8;
    579
}

#[inline(never)]
pub fn jump_state_268(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[268 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    98
}

#[inline(never)]
pub fn jump_state_269(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 69 as f64 * 0.001;
    817
}

#[inline(never)]
pub fn jump_state_270(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1890 as i64);
    336
}

#[inline(never)]
pub fn jump_state_271(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(272);
    1055
}

#[inline(never)]
pub fn jump_state_272(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 272));
    574
}

#[inline(never)]
pub fn jump_state_273(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(17);
    ctx.phase = (ctx.phase + 51) & 0xFF;
    93
}

#[inline(never)]
pub fn jump_state_274(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 18 as u8;
    812
}

#[inline(never)]
pub fn jump_state_275(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[275 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    331
}

#[inline(never)]
pub fn jump_state_276(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 76 as f64 * 0.001;
    1050
}

#[inline(never)]
pub fn jump_state_277(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1939 as i64);
    569
}

#[inline(never)]
pub fn jump_state_278(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(279);
    88
}

#[inline(never)]
pub fn jump_state_279(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 279));
    807
}

#[inline(never)]
pub fn jump_state_280(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(24);
    ctx.phase = (ctx.phase + 72) & 0xFF;
    326
}

#[inline(never)]
pub fn jump_state_281(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 25 as u8;
    1045
}

#[inline(never)]
pub fn jump_state_282(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[282 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    564
}

#[inline(never)]
pub fn jump_state_283(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 83 as f64 * 0.001;
    83
}

#[inline(never)]
pub fn jump_state_284(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(1988 as i64);
    802
}

#[inline(never)]
pub fn jump_state_285(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(286);
    321
}

#[inline(never)]
pub fn jump_state_286(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 286));
    1040
}

#[inline(never)]
pub fn jump_state_287(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(31);
    ctx.phase = (ctx.phase + 93) & 0xFF;
    559
}

#[inline(never)]
pub fn jump_state_288(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 32 as u8;
    78
}

#[inline(never)]
pub fn jump_state_289(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[289 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    797
}

#[inline(never)]
pub fn jump_state_290(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 90 as f64 * 0.001;
    316
}

#[inline(never)]
pub fn jump_state_291(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2037 as i64);
    1035
}

#[inline(never)]
pub fn jump_state_292(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(293);
    554
}

#[inline(never)]
pub fn jump_state_293(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 293));
    73
}

#[inline(never)]
pub fn jump_state_294(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(38);
    ctx.phase = (ctx.phase + 114) & 0xFF;
    792
}

#[inline(never)]
pub fn jump_state_295(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 39 as u8;
    311
}

#[inline(never)]
pub fn jump_state_296(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[296 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1030
}

#[inline(never)]
pub fn jump_state_297(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 97 as f64 * 0.001;
    549
}

#[inline(never)]
pub fn jump_state_298(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2086 as i64);
    68
}

#[inline(never)]
pub fn jump_state_299(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(300);
    787
}

#[inline(never)]
pub fn jump_state_300(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 300));
    306
}

#[inline(never)]
pub fn jump_state_301(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(45);
    ctx.phase = (ctx.phase + 7) & 0xFF;
    1025
}

#[inline(never)]
pub fn jump_state_302(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 46 as u8;
    544
}

#[inline(never)]
pub fn jump_state_303(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[303 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    63
}

#[inline(never)]
pub fn jump_state_304(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 4 as f64 * 0.001;
    782
}

#[inline(never)]
pub fn jump_state_305(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2135 as i64);
    301
}

#[inline(never)]
pub fn jump_state_306(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(307);
    1020
}

#[inline(never)]
pub fn jump_state_307(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 307));
    539
}

#[inline(never)]
pub fn jump_state_308(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(52);
    ctx.phase = (ctx.phase + 28) & 0xFF;
    58
}

#[inline(never)]
pub fn jump_state_309(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 53 as u8;
    777
}

#[inline(never)]
pub fn jump_state_310(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[310 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    296
}

#[inline(never)]
pub fn jump_state_311(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 11 as f64 * 0.001;
    1015
}

#[inline(never)]
pub fn jump_state_312(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2184 as i64);
    534
}

#[inline(never)]
pub fn jump_state_313(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(314);
    53
}

#[inline(never)]
pub fn jump_state_314(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 314));
    772
}

#[inline(never)]
pub fn jump_state_315(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(59);
    ctx.phase = (ctx.phase + 49) & 0xFF;
    291
}

#[inline(never)]
pub fn jump_state_316(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 60 as u8;
    1010
}

#[inline(never)]
pub fn jump_state_317(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[317 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    529
}

#[inline(never)]
pub fn jump_state_318(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 18 as f64 * 0.001;
    48
}

#[inline(never)]
pub fn jump_state_319(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2233 as i64);
    767
}

#[inline(never)]
pub fn jump_state_320(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(321);
    286
}

#[inline(never)]
pub fn jump_state_321(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 321));
    1005
}

#[inline(never)]
pub fn jump_state_322(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(66);
    ctx.phase = (ctx.phase + 70) & 0xFF;
    524
}

#[inline(never)]
pub fn jump_state_323(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 67 as u8;
    43
}

#[inline(never)]
pub fn jump_state_324(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[324 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    762
}

#[inline(never)]
pub fn jump_state_325(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 25 as f64 * 0.001;
    281
}

#[inline(never)]
pub fn jump_state_326(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2282 as i64);
    1000
}

#[inline(never)]
pub fn jump_state_327(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(328);
    519
}

#[inline(never)]
pub fn jump_state_328(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 328));
    38
}

#[inline(never)]
pub fn jump_state_329(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(73);
    ctx.phase = (ctx.phase + 91) & 0xFF;
    757
}

#[inline(never)]
pub fn jump_state_330(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 74 as u8;
    276
}

#[inline(never)]
pub fn jump_state_331(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[331 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    995
}

#[inline(never)]
pub fn jump_state_332(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 32 as f64 * 0.001;
    514
}

#[inline(never)]
pub fn jump_state_333(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2331 as i64);
    33
}

#[inline(never)]
pub fn jump_state_334(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(335);
    752
}

#[inline(never)]
pub fn jump_state_335(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 335));
    271
}

#[inline(never)]
pub fn jump_state_336(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(80);
    ctx.phase = (ctx.phase + 112) & 0xFF;
    990
}

#[inline(never)]
pub fn jump_state_337(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(28);
    ctx.phase ^= 81 as u8;
    509
}

#[inline(never)]
pub fn jump_state_338(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[338 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    28
}

#[inline(never)]
pub fn jump_state_339(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 39 as f64 * 0.001;
    747
}

#[inline(never)]
pub fn jump_state_340(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2380 as i64);
    266
}

#[inline(never)]
pub fn jump_state_341(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(342);
    985
}

#[inline(never)]
pub fn jump_state_342(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 342));
    504
}

#[inline(never)]
pub fn jump_state_343(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(87);
    ctx.phase = (ctx.phase + 5) & 0xFF;
    23
}

#[inline(never)]
pub fn jump_state_344(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(4);
    ctx.phase ^= 88 as u8;
    742
}

#[inline(never)]
pub fn jump_state_345(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[345 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    261
}

#[inline(never)]
pub fn jump_state_346(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 46 as f64 * 0.001;
    980
}

#[inline(never)]
pub fn jump_state_347(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2429 as i64);
    499
}

#[inline(never)]
pub fn jump_state_348(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(349);
    18
}

#[inline(never)]
pub fn jump_state_349(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 349));
    737
}

#[inline(never)]
pub fn jump_state_350(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(94);
    ctx.phase = (ctx.phase + 26) & 0xFF;
    256
}

#[inline(never)]
pub fn jump_state_351(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(11);
    ctx.phase ^= 95 as u8;
    975
}

#[inline(never)]
pub fn jump_state_352(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[352 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    494
}

#[inline(never)]
pub fn jump_state_353(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 53 as f64 * 0.001;
    13
}

#[inline(never)]
pub fn jump_state_354(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2478 as i64);
    732
}

#[inline(never)]
pub fn jump_state_355(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(356);
    251
}

#[inline(never)]
pub fn jump_state_356(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 356));
    970
}

#[inline(never)]
pub fn jump_state_357(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(101);
    ctx.phase = (ctx.phase + 47) & 0xFF;
    489
}

#[inline(never)]
pub fn jump_state_358(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(18);
    ctx.phase ^= 102 as u8;
    8
}

#[inline(never)]
pub fn jump_state_359(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[359 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    727
}

#[inline(never)]
pub fn jump_state_360(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 60 as f64 * 0.001;
    246
}

#[inline(never)]
pub fn jump_state_361(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2527 as i64);
    965
}

#[inline(never)]
pub fn jump_state_362(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(363);
    484
}

#[inline(never)]
pub fn jump_state_363(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 363));
    3
}

#[inline(never)]
pub fn jump_state_364(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(108);
    ctx.phase = (ctx.phase + 68) & 0xFF;
    722
}

#[inline(never)]
pub fn jump_state_365(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(25);
    ctx.phase ^= 109 as u8;
    241
}

#[inline(never)]
pub fn jump_state_366(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[366 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    960
}

#[inline(never)]
pub fn jump_state_367(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 67 as f64 * 0.001;
    479
}

#[inline(never)]
pub fn jump_state_368(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2576 as i64);
    1198
}

#[inline(never)]
pub fn jump_state_369(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(370);
    717
}

#[inline(never)]
pub fn jump_state_370(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 370));
    236
}

#[inline(never)]
pub fn jump_state_371(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(115);
    ctx.phase = (ctx.phase + 89) & 0xFF;
    955
}

#[inline(never)]
pub fn jump_state_372(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(1);
    ctx.phase ^= 116 as u8;
    474
}

#[inline(never)]
pub fn jump_state_373(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[373 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1193
}

#[inline(never)]
pub fn jump_state_374(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 74 as f64 * 0.001;
    712
}

#[inline(never)]
pub fn jump_state_375(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2625 as i64);
    231
}

#[inline(never)]
pub fn jump_state_376(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(377);
    950
}

#[inline(never)]
pub fn jump_state_377(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 377));
    469
}

#[inline(never)]
pub fn jump_state_378(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(122);
    ctx.phase = (ctx.phase + 110) & 0xFF;
    1188
}

#[inline(never)]
pub fn jump_state_379(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(8);
    ctx.phase ^= 123 as u8;
    707
}

#[inline(never)]
pub fn jump_state_380(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[380 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    226
}

#[inline(never)]
pub fn jump_state_381(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 81 as f64 * 0.001;
    945
}

#[inline(never)]
pub fn jump_state_382(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2674 as i64);
    464
}

#[inline(never)]
pub fn jump_state_383(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(384);
    1183
}

#[inline(never)]
pub fn jump_state_384(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 384));
    702
}

#[inline(never)]
pub fn jump_state_385(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(129);
    ctx.phase = (ctx.phase + 3) & 0xFF;
    221
}

#[inline(never)]
pub fn jump_state_386(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(15);
    ctx.phase ^= 130 as u8;
    940
}

#[inline(never)]
pub fn jump_state_387(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[387 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    459
}

#[inline(never)]
pub fn jump_state_388(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 88 as f64 * 0.001;
    1178
}

#[inline(never)]
pub fn jump_state_389(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2723 as i64);
    697
}

#[inline(never)]
pub fn jump_state_390(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(391);
    216
}

#[inline(never)]
pub fn jump_state_391(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 391));
    935
}

#[inline(never)]
pub fn jump_state_392(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(136);
    ctx.phase = (ctx.phase + 24) & 0xFF;
    454
}

#[inline(never)]
pub fn jump_state_393(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(22);
    ctx.phase ^= 137 as u8;
    1173
}

#[inline(never)]
pub fn jump_state_394(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[394 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    692
}

#[inline(never)]
pub fn jump_state_395(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 95 as f64 * 0.001;
    211
}

#[inline(never)]
pub fn jump_state_396(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2772 as i64);
    930
}

#[inline(never)]
pub fn jump_state_397(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(398);
    449
}

#[inline(never)]
pub fn jump_state_398(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 398));
    1168
}

#[inline(never)]
pub fn jump_state_399(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(143);
    ctx.phase = (ctx.phase + 45) & 0xFF;
    687
}

#[inline(never)]
pub fn jump_state_400(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(29);
    ctx.phase ^= 144 as u8;
    206
}

#[inline(never)]
pub fn jump_state_401(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[401 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    925
}

#[inline(never)]
pub fn jump_state_402(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 2 as f64 * 0.001;
    444
}

#[inline(never)]
pub fn jump_state_403(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2821 as i64);
    1163
}

#[inline(never)]
pub fn jump_state_404(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(405);
    682
}

#[inline(never)]
pub fn jump_state_405(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 405));
    201
}

#[inline(never)]
pub fn jump_state_406(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(150);
    ctx.phase = (ctx.phase + 66) & 0xFF;
    920
}

#[inline(never)]
pub fn jump_state_407(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(5);
    ctx.phase ^= 151 as u8;
    439
}

#[inline(never)]
pub fn jump_state_408(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[408 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1158
}

#[inline(never)]
pub fn jump_state_409(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 9 as f64 * 0.001;
    677
}

#[inline(never)]
pub fn jump_state_410(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2870 as i64);
    196
}

#[inline(never)]
pub fn jump_state_411(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(412);
    915
}

#[inline(never)]
pub fn jump_state_412(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 412));
    434
}

#[inline(never)]
pub fn jump_state_413(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(157);
    ctx.phase = (ctx.phase + 87) & 0xFF;
    1153
}

#[inline(never)]
pub fn jump_state_414(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(12);
    ctx.phase ^= 158 as u8;
    672
}

#[inline(never)]
pub fn jump_state_415(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[415 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    191
}

#[inline(never)]
pub fn jump_state_416(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 16 as f64 * 0.001;
    910
}

#[inline(never)]
pub fn jump_state_417(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2919 as i64);
    429
}

#[inline(never)]
pub fn jump_state_418(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(419);
    1148
}

#[inline(never)]
pub fn jump_state_419(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 419));
    667
}

#[inline(never)]
pub fn jump_state_420(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(164);
    ctx.phase = (ctx.phase + 108) & 0xFF;
    186
}

#[inline(never)]
pub fn jump_state_421(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(19);
    ctx.phase ^= 165 as u8;
    905
}

#[inline(never)]
pub fn jump_state_422(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[422 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    424
}

#[inline(never)]
pub fn jump_state_423(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 23 as f64 * 0.001;
    1143
}

#[inline(never)]
pub fn jump_state_424(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(2968 as i64);
    662
}

#[inline(never)]
pub fn jump_state_425(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(426);
    181
}

#[inline(never)]
pub fn jump_state_426(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 426));
    900
}

#[inline(never)]
pub fn jump_state_427(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(171);
    ctx.phase = (ctx.phase + 1) & 0xFF;
    419
}

#[inline(never)]
pub fn jump_state_428(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(26);
    ctx.phase ^= 172 as u8;
    1138
}

#[inline(never)]
pub fn jump_state_429(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[429 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    657
}

#[inline(never)]
pub fn jump_state_430(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 30 as f64 * 0.001;
    176
}

#[inline(never)]
pub fn jump_state_431(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3017 as i64);
    895
}

#[inline(never)]
pub fn jump_state_432(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(433);
    414
}

#[inline(never)]
pub fn jump_state_433(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 433));
    1133
}

#[inline(never)]
pub fn jump_state_434(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(178);
    ctx.phase = (ctx.phase + 22) & 0xFF;
    652
}

#[inline(never)]
pub fn jump_state_435(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 179 as u8;
    171
}

#[inline(never)]
pub fn jump_state_436(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[436 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    890
}

#[inline(never)]
pub fn jump_state_437(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 37 as f64 * 0.001;
    409
}

#[inline(never)]
pub fn jump_state_438(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3066 as i64);
    1128
}

#[inline(never)]
pub fn jump_state_439(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(440);
    647
}

#[inline(never)]
pub fn jump_state_440(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 440));
    166
}

#[inline(never)]
pub fn jump_state_441(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(185);
    ctx.phase = (ctx.phase + 43) & 0xFF;
    885
}

#[inline(never)]
pub fn jump_state_442(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 186 as u8;
    404
}

#[inline(never)]
pub fn jump_state_443(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[443 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1123
}

#[inline(never)]
pub fn jump_state_444(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 44 as f64 * 0.001;
    642
}

#[inline(never)]
pub fn jump_state_445(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3115 as i64);
    161
}

#[inline(never)]
pub fn jump_state_446(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(447);
    880
}

#[inline(never)]
pub fn jump_state_447(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 447));
    399
}

#[inline(never)]
pub fn jump_state_448(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(192);
    ctx.phase = (ctx.phase + 64) & 0xFF;
    1118
}

#[inline(never)]
pub fn jump_state_449(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 193 as u8;
    637
}

#[inline(never)]
pub fn jump_state_450(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[450 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    156
}

#[inline(never)]
pub fn jump_state_451(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 51 as f64 * 0.001;
    875
}

#[inline(never)]
pub fn jump_state_452(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3164 as i64);
    394
}

#[inline(never)]
pub fn jump_state_453(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(454);
    1113
}

#[inline(never)]
pub fn jump_state_454(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 454));
    632
}

#[inline(never)]
pub fn jump_state_455(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(199);
    ctx.phase = (ctx.phase + 85) & 0xFF;
    151
}

#[inline(never)]
pub fn jump_state_456(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 200 as u8;
    870
}

#[inline(never)]
pub fn jump_state_457(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[457 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    389
}

#[inline(never)]
pub fn jump_state_458(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 58 as f64 * 0.001;
    1108
}

#[inline(never)]
pub fn jump_state_459(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3213 as i64);
    627
}

#[inline(never)]
pub fn jump_state_460(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(461);
    146
}

#[inline(never)]
pub fn jump_state_461(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 461));
    865
}

#[inline(never)]
pub fn jump_state_462(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(206);
    ctx.phase = (ctx.phase + 106) & 0xFF;
    384
}

#[inline(never)]
pub fn jump_state_463(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 207 as u8;
    1103
}

#[inline(never)]
pub fn jump_state_464(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[464 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    622
}

#[inline(never)]
pub fn jump_state_465(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 65 as f64 * 0.001;
    141
}

#[inline(never)]
pub fn jump_state_466(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3262 as i64);
    860
}

#[inline(never)]
pub fn jump_state_467(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(468);
    379
}

#[inline(never)]
pub fn jump_state_468(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 468));
    1098
}

#[inline(never)]
pub fn jump_state_469(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(213);
    ctx.phase = (ctx.phase + 127) & 0xFF;
    617
}

#[inline(never)]
pub fn jump_state_470(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 214 as u8;
    136
}

#[inline(never)]
pub fn jump_state_471(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[471 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    855
}

#[inline(never)]
pub fn jump_state_472(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 72 as f64 * 0.001;
    374
}

#[inline(never)]
pub fn jump_state_473(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3311 as i64);
    1093
}

#[inline(never)]
pub fn jump_state_474(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(475);
    612
}

#[inline(never)]
pub fn jump_state_475(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 475));
    131
}

#[inline(never)]
pub fn jump_state_476(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(220);
    ctx.phase = (ctx.phase + 20) & 0xFF;
    850
}

#[inline(never)]
pub fn jump_state_477(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 221 as u8;
    369
}

#[inline(never)]
pub fn jump_state_478(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[478 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1088
}

#[inline(never)]
pub fn jump_state_479(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 79 as f64 * 0.001;
    607
}

#[inline(never)]
pub fn jump_state_480(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3360 as i64);
    126
}

#[inline(never)]
pub fn jump_state_481(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(482);
    845
}

#[inline(never)]
pub fn jump_state_482(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 482));
    364
}

#[inline(never)]
pub fn jump_state_483(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(227);
    ctx.phase = (ctx.phase + 41) & 0xFF;
    1083
}

#[inline(never)]
pub fn jump_state_484(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 228 as u8;
    602
}

#[inline(never)]
pub fn jump_state_485(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[485 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    121
}

#[inline(never)]
pub fn jump_state_486(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 86 as f64 * 0.001;
    840
}

#[inline(never)]
pub fn jump_state_487(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3409 as i64);
    359
}

#[inline(never)]
pub fn jump_state_488(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(489);
    1078
}

#[inline(never)]
pub fn jump_state_489(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 489));
    597
}

#[inline(never)]
pub fn jump_state_490(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(234);
    ctx.phase = (ctx.phase + 62) & 0xFF;
    116
}

#[inline(never)]
pub fn jump_state_491(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 235 as u8;
    835
}

#[inline(never)]
pub fn jump_state_492(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[492 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    354
}

#[inline(never)]
pub fn jump_state_493(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 93 as f64 * 0.001;
    1073
}

#[inline(never)]
pub fn jump_state_494(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3458 as i64);
    592
}

#[inline(never)]
pub fn jump_state_495(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(496);
    111
}

#[inline(never)]
pub fn jump_state_496(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 496));
    830
}

#[inline(never)]
pub fn jump_state_497(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(241);
    ctx.phase = (ctx.phase + 83) & 0xFF;
    349
}

#[inline(never)]
pub fn jump_state_498(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 242 as u8;
    1068
}

#[inline(never)]
pub fn jump_state_499(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[499 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    587
}

#[inline(never)]
pub fn jump_state_500(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 0 as f64 * 0.001;
    106
}

#[inline(never)]
pub fn jump_state_501(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3507 as i64);
    825
}

#[inline(never)]
pub fn jump_state_502(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(503);
    344
}

#[inline(never)]
pub fn jump_state_503(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 503));
    1063
}

#[inline(never)]
pub fn jump_state_504(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(248);
    ctx.phase = (ctx.phase + 104) & 0xFF;
    582
}

#[inline(never)]
pub fn jump_state_505(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 249 as u8;
    101
}

#[inline(never)]
pub fn jump_state_506(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[506 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    820
}

#[inline(never)]
pub fn jump_state_507(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 7 as f64 * 0.001;
    339
}

#[inline(never)]
pub fn jump_state_508(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3556 as i64);
    1058
}

#[inline(never)]
pub fn jump_state_509(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(510);
    577
}

#[inline(never)]
pub fn jump_state_510(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 510));
    96
}

#[inline(never)]
pub fn jump_state_511(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(255);
    ctx.phase = (ctx.phase + 125) & 0xFF;
    815
}

#[inline(never)]
pub fn jump_state_512(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 0 as u8;
    334
}

#[inline(never)]
pub fn jump_state_513(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[513 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1053
}

#[inline(never)]
pub fn jump_state_514(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 14 as f64 * 0.001;
    572
}

#[inline(never)]
pub fn jump_state_515(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3605 as i64);
    91
}

#[inline(never)]
pub fn jump_state_516(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(517);
    810
}

#[inline(never)]
pub fn jump_state_517(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 517));
    329
}

#[inline(never)]
pub fn jump_state_518(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(6);
    ctx.phase = (ctx.phase + 18) & 0xFF;
    1048
}

#[inline(never)]
pub fn jump_state_519(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 7 as u8;
    567
}

#[inline(never)]
pub fn jump_state_520(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[520 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    86
}

#[inline(never)]
pub fn jump_state_521(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 21 as f64 * 0.001;
    805
}

#[inline(never)]
pub fn jump_state_522(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3654 as i64);
    324
}

#[inline(never)]
pub fn jump_state_523(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(524);
    1043
}

#[inline(never)]
pub fn jump_state_524(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 524));
    562
}

#[inline(never)]
pub fn jump_state_525(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(13);
    ctx.phase = (ctx.phase + 39) & 0xFF;
    81
}

#[inline(never)]
pub fn jump_state_526(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 14 as u8;
    800
}

#[inline(never)]
pub fn jump_state_527(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[527 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    319
}

#[inline(never)]
pub fn jump_state_528(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 28 as f64 * 0.001;
    1038
}

#[inline(never)]
pub fn jump_state_529(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3703 as i64);
    557
}

#[inline(never)]
pub fn jump_state_530(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(531);
    76
}

#[inline(never)]
pub fn jump_state_531(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 531));
    795
}

#[inline(never)]
pub fn jump_state_532(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(20);
    ctx.phase = (ctx.phase + 60) & 0xFF;
    314
}

#[inline(never)]
pub fn jump_state_533(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 21 as u8;
    1033
}

#[inline(never)]
pub fn jump_state_534(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[534 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    552
}

#[inline(never)]
pub fn jump_state_535(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 35 as f64 * 0.001;
    71
}

#[inline(never)]
pub fn jump_state_536(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3752 as i64);
    790
}

#[inline(never)]
pub fn jump_state_537(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(538);
    309
}

#[inline(never)]
pub fn jump_state_538(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 538));
    1028
}

#[inline(never)]
pub fn jump_state_539(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(27);
    ctx.phase = (ctx.phase + 81) & 0xFF;
    547
}

#[inline(never)]
pub fn jump_state_540(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 28 as u8;
    66
}

#[inline(never)]
pub fn jump_state_541(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[541 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    785
}

#[inline(never)]
pub fn jump_state_542(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 42 as f64 * 0.001;
    304
}

#[inline(never)]
pub fn jump_state_543(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3801 as i64);
    1023
}

#[inline(never)]
pub fn jump_state_544(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(545);
    542
}

#[inline(never)]
pub fn jump_state_545(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 545));
    61
}

#[inline(never)]
pub fn jump_state_546(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(34);
    ctx.phase = (ctx.phase + 102) & 0xFF;
    780
}

#[inline(never)]
pub fn jump_state_547(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 35 as u8;
    299
}

#[inline(never)]
pub fn jump_state_548(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[548 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1018
}

#[inline(never)]
pub fn jump_state_549(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 49 as f64 * 0.001;
    537
}

#[inline(never)]
pub fn jump_state_550(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3850 as i64);
    56
}

#[inline(never)]
pub fn jump_state_551(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(552);
    775
}

#[inline(never)]
pub fn jump_state_552(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 552));
    294
}

#[inline(never)]
pub fn jump_state_553(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(41);
    ctx.phase = (ctx.phase + 123) & 0xFF;
    1013
}

#[inline(never)]
pub fn jump_state_554(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(28);
    ctx.phase ^= 42 as u8;
    532
}

#[inline(never)]
pub fn jump_state_555(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[555 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    51
}

#[inline(never)]
pub fn jump_state_556(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 56 as f64 * 0.001;
    770
}

#[inline(never)]
pub fn jump_state_557(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3899 as i64);
    289
}

#[inline(never)]
pub fn jump_state_558(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(559);
    1008
}

#[inline(never)]
pub fn jump_state_559(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 559));
    527
}

#[inline(never)]
pub fn jump_state_560(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(48);
    ctx.phase = (ctx.phase + 16) & 0xFF;
    46
}

#[inline(never)]
pub fn jump_state_561(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(4);
    ctx.phase ^= 49 as u8;
    765
}

#[inline(never)]
pub fn jump_state_562(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[562 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    284
}

#[inline(never)]
pub fn jump_state_563(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 63 as f64 * 0.001;
    1003
}

#[inline(never)]
pub fn jump_state_564(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3948 as i64);
    522
}

#[inline(never)]
pub fn jump_state_565(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(566);
    41
}

#[inline(never)]
pub fn jump_state_566(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 566));
    760
}

#[inline(never)]
pub fn jump_state_567(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(55);
    ctx.phase = (ctx.phase + 37) & 0xFF;
    279
}

#[inline(never)]
pub fn jump_state_568(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(11);
    ctx.phase ^= 56 as u8;
    998
}

#[inline(never)]
pub fn jump_state_569(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[569 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    517
}

#[inline(never)]
pub fn jump_state_570(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 70 as f64 * 0.001;
    36
}

#[inline(never)]
pub fn jump_state_571(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(3997 as i64);
    755
}

#[inline(never)]
pub fn jump_state_572(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(573);
    274
}

#[inline(never)]
pub fn jump_state_573(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 573));
    993
}

#[inline(never)]
pub fn jump_state_574(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(62);
    ctx.phase = (ctx.phase + 58) & 0xFF;
    512
}

#[inline(never)]
pub fn jump_state_575(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(18);
    ctx.phase ^= 63 as u8;
    31
}

#[inline(never)]
pub fn jump_state_576(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[576 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    750
}

#[inline(never)]
pub fn jump_state_577(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 77 as f64 * 0.001;
    269
}

#[inline(never)]
pub fn jump_state_578(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4046 as i64);
    988
}

#[inline(never)]
pub fn jump_state_579(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(580);
    507
}

#[inline(never)]
pub fn jump_state_580(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 580));
    26
}

#[inline(never)]
pub fn jump_state_581(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(69);
    ctx.phase = (ctx.phase + 79) & 0xFF;
    745
}

#[inline(never)]
pub fn jump_state_582(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(25);
    ctx.phase ^= 70 as u8;
    264
}

#[inline(never)]
pub fn jump_state_583(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[583 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    983
}

#[inline(never)]
pub fn jump_state_584(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 84 as f64 * 0.001;
    502
}

#[inline(never)]
pub fn jump_state_585(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4095 as i64);
    21
}

#[inline(never)]
pub fn jump_state_586(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(587);
    740
}

#[inline(never)]
pub fn jump_state_587(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 587));
    259
}

#[inline(never)]
pub fn jump_state_588(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(76);
    ctx.phase = (ctx.phase + 100) & 0xFF;
    978
}

#[inline(never)]
pub fn jump_state_589(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(1);
    ctx.phase ^= 77 as u8;
    497
}

#[inline(never)]
pub fn jump_state_590(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[590 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    16
}

#[inline(never)]
pub fn jump_state_591(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 91 as f64 * 0.001;
    735
}

#[inline(never)]
pub fn jump_state_592(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4144 as i64);
    254
}

#[inline(never)]
pub fn jump_state_593(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(594);
    973
}

#[inline(never)]
pub fn jump_state_594(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 594));
    492
}

#[inline(never)]
pub fn jump_state_595(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(83);
    ctx.phase = (ctx.phase + 121) & 0xFF;
    11
}

#[inline(never)]
pub fn jump_state_596(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(8);
    ctx.phase ^= 84 as u8;
    730
}

#[inline(never)]
pub fn jump_state_597(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[597 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    249
}

#[inline(never)]
pub fn jump_state_598(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 98 as f64 * 0.001;
    968
}

#[inline(never)]
pub fn jump_state_599(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4193 as i64);
    487
}

#[inline(never)]
pub fn jump_state_600(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(601);
    6
}

#[inline(never)]
pub fn jump_state_601(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 601));
    725
}

#[inline(never)]
pub fn jump_state_602(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(90);
    ctx.phase = (ctx.phase + 14) & 0xFF;
    244
}

#[inline(never)]
pub fn jump_state_603(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(15);
    ctx.phase ^= 91 as u8;
    963
}

#[inline(never)]
pub fn jump_state_604(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[604 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    482
}

#[inline(never)]
pub fn jump_state_605(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 5 as f64 * 0.001;
    1
}

#[inline(never)]
pub fn jump_state_606(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4242 as i64);
    720
}

#[inline(never)]
pub fn jump_state_607(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(608);
    239
}

#[inline(never)]
pub fn jump_state_608(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 608));
    958
}

#[inline(never)]
pub fn jump_state_609(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(97);
    ctx.phase = (ctx.phase + 35) & 0xFF;
    477
}

#[inline(never)]
pub fn jump_state_610(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(22);
    ctx.phase ^= 98 as u8;
    1196
}

#[inline(never)]
pub fn jump_state_611(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[611 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    715
}

#[inline(never)]
pub fn jump_state_612(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 12 as f64 * 0.001;
    234
}

#[inline(never)]
pub fn jump_state_613(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4291 as i64);
    953
}

#[inline(never)]
pub fn jump_state_614(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(615);
    472
}

#[inline(never)]
pub fn jump_state_615(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 615));
    1191
}

#[inline(never)]
pub fn jump_state_616(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(104);
    ctx.phase = (ctx.phase + 56) & 0xFF;
    710
}

#[inline(never)]
pub fn jump_state_617(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(29);
    ctx.phase ^= 105 as u8;
    229
}

#[inline(never)]
pub fn jump_state_618(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[618 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    948
}

#[inline(never)]
pub fn jump_state_619(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 19 as f64 * 0.001;
    467
}

#[inline(never)]
pub fn jump_state_620(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4340 as i64);
    1186
}

#[inline(never)]
pub fn jump_state_621(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(622);
    705
}

#[inline(never)]
pub fn jump_state_622(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 622));
    224
}

#[inline(never)]
pub fn jump_state_623(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(111);
    ctx.phase = (ctx.phase + 77) & 0xFF;
    943
}

#[inline(never)]
pub fn jump_state_624(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(5);
    ctx.phase ^= 112 as u8;
    462
}

#[inline(never)]
pub fn jump_state_625(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[625 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1181
}

#[inline(never)]
pub fn jump_state_626(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 26 as f64 * 0.001;
    700
}

#[inline(never)]
pub fn jump_state_627(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4389 as i64);
    219
}

#[inline(never)]
pub fn jump_state_628(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(629);
    938
}

#[inline(never)]
pub fn jump_state_629(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 629));
    457
}

#[inline(never)]
pub fn jump_state_630(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(118);
    ctx.phase = (ctx.phase + 98) & 0xFF;
    1176
}

#[inline(never)]
pub fn jump_state_631(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(12);
    ctx.phase ^= 119 as u8;
    695
}

#[inline(never)]
pub fn jump_state_632(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[632 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    214
}

#[inline(never)]
pub fn jump_state_633(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 33 as f64 * 0.001;
    933
}

#[inline(never)]
pub fn jump_state_634(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4438 as i64);
    452
}

#[inline(never)]
pub fn jump_state_635(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(636);
    1171
}

#[inline(never)]
pub fn jump_state_636(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 636));
    690
}

#[inline(never)]
pub fn jump_state_637(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(125);
    ctx.phase = (ctx.phase + 119) & 0xFF;
    209
}

#[inline(never)]
pub fn jump_state_638(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(19);
    ctx.phase ^= 126 as u8;
    928
}

#[inline(never)]
pub fn jump_state_639(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[639 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    447
}

#[inline(never)]
pub fn jump_state_640(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 40 as f64 * 0.001;
    1166
}

#[inline(never)]
pub fn jump_state_641(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4487 as i64);
    685
}

#[inline(never)]
pub fn jump_state_642(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(643);
    204
}

#[inline(never)]
pub fn jump_state_643(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 643));
    923
}

#[inline(never)]
pub fn jump_state_644(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(132);
    ctx.phase = (ctx.phase + 12) & 0xFF;
    442
}

#[inline(never)]
pub fn jump_state_645(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(26);
    ctx.phase ^= 133 as u8;
    1161
}

#[inline(never)]
pub fn jump_state_646(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[646 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    680
}

#[inline(never)]
pub fn jump_state_647(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 47 as f64 * 0.001;
    199
}

#[inline(never)]
pub fn jump_state_648(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4536 as i64);
    918
}

#[inline(never)]
pub fn jump_state_649(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(650);
    437
}

#[inline(never)]
pub fn jump_state_650(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 650));
    1156
}

#[inline(never)]
pub fn jump_state_651(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(139);
    ctx.phase = (ctx.phase + 33) & 0xFF;
    675
}

#[inline(never)]
pub fn jump_state_652(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 140 as u8;
    194
}

#[inline(never)]
pub fn jump_state_653(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[653 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    913
}

#[inline(never)]
pub fn jump_state_654(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 54 as f64 * 0.001;
    432
}

#[inline(never)]
pub fn jump_state_655(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4585 as i64);
    1151
}

#[inline(never)]
pub fn jump_state_656(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(657);
    670
}

#[inline(never)]
pub fn jump_state_657(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 657));
    189
}

#[inline(never)]
pub fn jump_state_658(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(146);
    ctx.phase = (ctx.phase + 54) & 0xFF;
    908
}

#[inline(never)]
pub fn jump_state_659(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 147 as u8;
    427
}

#[inline(never)]
pub fn jump_state_660(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[660 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1146
}

#[inline(never)]
pub fn jump_state_661(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 61 as f64 * 0.001;
    665
}

#[inline(never)]
pub fn jump_state_662(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4634 as i64);
    184
}

#[inline(never)]
pub fn jump_state_663(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(664);
    903
}

#[inline(never)]
pub fn jump_state_664(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 664));
    422
}

#[inline(never)]
pub fn jump_state_665(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(153);
    ctx.phase = (ctx.phase + 75) & 0xFF;
    1141
}

#[inline(never)]
pub fn jump_state_666(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 154 as u8;
    660
}

#[inline(never)]
pub fn jump_state_667(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[667 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    179
}

#[inline(never)]
pub fn jump_state_668(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 68 as f64 * 0.001;
    898
}

#[inline(never)]
pub fn jump_state_669(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4683 as i64);
    417
}

#[inline(never)]
pub fn jump_state_670(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(671);
    1136
}

#[inline(never)]
pub fn jump_state_671(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 671));
    655
}

#[inline(never)]
pub fn jump_state_672(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(160);
    ctx.phase = (ctx.phase + 96) & 0xFF;
    174
}

#[inline(never)]
pub fn jump_state_673(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 161 as u8;
    893
}

#[inline(never)]
pub fn jump_state_674(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[674 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    412
}

#[inline(never)]
pub fn jump_state_675(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 75 as f64 * 0.001;
    1131
}

#[inline(never)]
pub fn jump_state_676(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4732 as i64);
    650
}

#[inline(never)]
pub fn jump_state_677(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(678);
    169
}

#[inline(never)]
pub fn jump_state_678(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 678));
    888
}

#[inline(never)]
pub fn jump_state_679(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(167);
    ctx.phase = (ctx.phase + 117) & 0xFF;
    407
}

#[inline(never)]
pub fn jump_state_680(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 168 as u8;
    1126
}

#[inline(never)]
pub fn jump_state_681(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[681 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    645
}

#[inline(never)]
pub fn jump_state_682(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 82 as f64 * 0.001;
    164
}

#[inline(never)]
pub fn jump_state_683(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4781 as i64);
    883
}

#[inline(never)]
pub fn jump_state_684(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(685);
    402
}

#[inline(never)]
pub fn jump_state_685(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 685));
    1121
}

#[inline(never)]
pub fn jump_state_686(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(174);
    ctx.phase = (ctx.phase + 10) & 0xFF;
    640
}

#[inline(never)]
pub fn jump_state_687(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 175 as u8;
    159
}

#[inline(never)]
pub fn jump_state_688(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[688 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    878
}

#[inline(never)]
pub fn jump_state_689(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 89 as f64 * 0.001;
    397
}

#[inline(never)]
pub fn jump_state_690(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4830 as i64);
    1116
}

#[inline(never)]
pub fn jump_state_691(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(692);
    635
}

#[inline(never)]
pub fn jump_state_692(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 692));
    154
}

#[inline(never)]
pub fn jump_state_693(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(181);
    ctx.phase = (ctx.phase + 31) & 0xFF;
    873
}

#[inline(never)]
pub fn jump_state_694(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 182 as u8;
    392
}

#[inline(never)]
pub fn jump_state_695(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[695 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1111
}

#[inline(never)]
pub fn jump_state_696(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 96 as f64 * 0.001;
    630
}

#[inline(never)]
pub fn jump_state_697(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4879 as i64);
    149
}

#[inline(never)]
pub fn jump_state_698(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(699);
    868
}

#[inline(never)]
pub fn jump_state_699(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 699));
    387
}

#[inline(never)]
pub fn jump_state_700(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(188);
    ctx.phase = (ctx.phase + 52) & 0xFF;
    1106
}

#[inline(never)]
pub fn jump_state_701(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 189 as u8;
    625
}

#[inline(never)]
pub fn jump_state_702(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[702 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    144
}

#[inline(never)]
pub fn jump_state_703(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 3 as f64 * 0.001;
    863
}

#[inline(never)]
pub fn jump_state_704(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4928 as i64);
    382
}

#[inline(never)]
pub fn jump_state_705(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(706);
    1101
}

#[inline(never)]
pub fn jump_state_706(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 706));
    620
}

#[inline(never)]
pub fn jump_state_707(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(195);
    ctx.phase = (ctx.phase + 73) & 0xFF;
    139
}

#[inline(never)]
pub fn jump_state_708(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 196 as u8;
    858
}

#[inline(never)]
pub fn jump_state_709(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[709 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    377
}

#[inline(never)]
pub fn jump_state_710(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 10 as f64 * 0.001;
    1096
}

#[inline(never)]
pub fn jump_state_711(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(4977 as i64);
    615
}

#[inline(never)]
pub fn jump_state_712(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(713);
    134
}

#[inline(never)]
pub fn jump_state_713(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 713));
    853
}

#[inline(never)]
pub fn jump_state_714(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(202);
    ctx.phase = (ctx.phase + 94) & 0xFF;
    372
}

#[inline(never)]
pub fn jump_state_715(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 203 as u8;
    1091
}

#[inline(never)]
pub fn jump_state_716(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[716 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    610
}

#[inline(never)]
pub fn jump_state_717(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 17 as f64 * 0.001;
    129
}

#[inline(never)]
pub fn jump_state_718(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5026 as i64);
    848
}

#[inline(never)]
pub fn jump_state_719(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(720);
    367
}

#[inline(never)]
pub fn jump_state_720(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 720));
    1086
}

#[inline(never)]
pub fn jump_state_721(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(209);
    ctx.phase = (ctx.phase + 115) & 0xFF;
    605
}

#[inline(never)]
pub fn jump_state_722(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 210 as u8;
    124
}

#[inline(never)]
pub fn jump_state_723(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[723 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    843
}

#[inline(never)]
pub fn jump_state_724(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 24 as f64 * 0.001;
    362
}

#[inline(never)]
pub fn jump_state_725(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5075 as i64);
    1081
}

#[inline(never)]
pub fn jump_state_726(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(727);
    600
}

#[inline(never)]
pub fn jump_state_727(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 727));
    119
}

#[inline(never)]
pub fn jump_state_728(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(216);
    ctx.phase = (ctx.phase + 8) & 0xFF;
    838
}

#[inline(never)]
pub fn jump_state_729(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 217 as u8;
    357
}

#[inline(never)]
pub fn jump_state_730(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[730 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1076
}

#[inline(never)]
pub fn jump_state_731(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 31 as f64 * 0.001;
    595
}

#[inline(never)]
pub fn jump_state_732(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5124 as i64);
    114
}

#[inline(never)]
pub fn jump_state_733(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(734);
    833
}

#[inline(never)]
pub fn jump_state_734(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 734));
    352
}

#[inline(never)]
pub fn jump_state_735(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(223);
    ctx.phase = (ctx.phase + 29) & 0xFF;
    1071
}

#[inline(never)]
pub fn jump_state_736(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 224 as u8;
    590
}

#[inline(never)]
pub fn jump_state_737(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[737 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    109
}

#[inline(never)]
pub fn jump_state_738(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 38 as f64 * 0.001;
    828
}

#[inline(never)]
pub fn jump_state_739(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5173 as i64);
    347
}

#[inline(never)]
pub fn jump_state_740(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(741);
    1066
}

#[inline(never)]
pub fn jump_state_741(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 741));
    585
}

#[inline(never)]
pub fn jump_state_742(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(230);
    ctx.phase = (ctx.phase + 50) & 0xFF;
    104
}

#[inline(never)]
pub fn jump_state_743(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 231 as u8;
    823
}

#[inline(never)]
pub fn jump_state_744(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[744 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    342
}

#[inline(never)]
pub fn jump_state_745(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 45 as f64 * 0.001;
    1061
}

#[inline(never)]
pub fn jump_state_746(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5222 as i64);
    580
}

#[inline(never)]
pub fn jump_state_747(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(748);
    99
}

#[inline(never)]
pub fn jump_state_748(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 748));
    818
}

#[inline(never)]
pub fn jump_state_749(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(237);
    ctx.phase = (ctx.phase + 71) & 0xFF;
    337
}

#[inline(never)]
pub fn jump_state_750(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 238 as u8;
    1056
}

#[inline(never)]
pub fn jump_state_751(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[751 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    575
}

#[inline(never)]
pub fn jump_state_752(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 52 as f64 * 0.001;
    94
}

#[inline(never)]
pub fn jump_state_753(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5271 as i64);
    813
}

#[inline(never)]
pub fn jump_state_754(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(755);
    332
}

#[inline(never)]
pub fn jump_state_755(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 755));
    1051
}

#[inline(never)]
pub fn jump_state_756(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(244);
    ctx.phase = (ctx.phase + 92) & 0xFF;
    570
}

#[inline(never)]
pub fn jump_state_757(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 245 as u8;
    89
}

#[inline(never)]
pub fn jump_state_758(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[758 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    808
}

#[inline(never)]
pub fn jump_state_759(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 59 as f64 * 0.001;
    327
}

#[inline(never)]
pub fn jump_state_760(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5320 as i64);
    1046
}

#[inline(never)]
pub fn jump_state_761(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(762);
    565
}

#[inline(never)]
pub fn jump_state_762(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 762));
    84
}

#[inline(never)]
pub fn jump_state_763(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(251);
    ctx.phase = (ctx.phase + 113) & 0xFF;
    803
}

#[inline(never)]
pub fn jump_state_764(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 252 as u8;
    322
}

#[inline(never)]
pub fn jump_state_765(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[765 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1041
}

#[inline(never)]
pub fn jump_state_766(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 66 as f64 * 0.001;
    560
}

#[inline(never)]
pub fn jump_state_767(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5369 as i64);
    79
}

#[inline(never)]
pub fn jump_state_768(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(769);
    798
}

#[inline(never)]
pub fn jump_state_769(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 769));
    317
}

#[inline(never)]
pub fn jump_state_770(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(2);
    ctx.phase = (ctx.phase + 6) & 0xFF;
    1036
}

#[inline(never)]
pub fn jump_state_771(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(28);
    ctx.phase ^= 3 as u8;
    555
}

#[inline(never)]
pub fn jump_state_772(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[772 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    74
}

#[inline(never)]
pub fn jump_state_773(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 73 as f64 * 0.001;
    793
}

#[inline(never)]
pub fn jump_state_774(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5418 as i64);
    312
}

#[inline(never)]
pub fn jump_state_775(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(776);
    1031
}

#[inline(never)]
pub fn jump_state_776(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 776));
    550
}

#[inline(never)]
pub fn jump_state_777(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(9);
    ctx.phase = (ctx.phase + 27) & 0xFF;
    69
}

#[inline(never)]
pub fn jump_state_778(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(4);
    ctx.phase ^= 10 as u8;
    788
}

#[inline(never)]
pub fn jump_state_779(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[779 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    307
}

#[inline(never)]
pub fn jump_state_780(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 80 as f64 * 0.001;
    1026
}

#[inline(never)]
pub fn jump_state_781(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5467 as i64);
    545
}

#[inline(never)]
pub fn jump_state_782(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(783);
    64
}

#[inline(never)]
pub fn jump_state_783(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 783));
    783
}

#[inline(never)]
pub fn jump_state_784(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(16);
    ctx.phase = (ctx.phase + 48) & 0xFF;
    302
}

#[inline(never)]
pub fn jump_state_785(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(11);
    ctx.phase ^= 17 as u8;
    1021
}

#[inline(never)]
pub fn jump_state_786(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[786 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    540
}

#[inline(never)]
pub fn jump_state_787(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 87 as f64 * 0.001;
    59
}

#[inline(never)]
pub fn jump_state_788(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5516 as i64);
    778
}

#[inline(never)]
pub fn jump_state_789(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(790);
    297
}

#[inline(never)]
pub fn jump_state_790(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 790));
    1016
}

#[inline(never)]
pub fn jump_state_791(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(23);
    ctx.phase = (ctx.phase + 69) & 0xFF;
    535
}

#[inline(never)]
pub fn jump_state_792(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(18);
    ctx.phase ^= 24 as u8;
    54
}

#[inline(never)]
pub fn jump_state_793(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[793 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    773
}

#[inline(never)]
pub fn jump_state_794(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 94 as f64 * 0.001;
    292
}

#[inline(never)]
pub fn jump_state_795(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5565 as i64);
    1011
}

#[inline(never)]
pub fn jump_state_796(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(797);
    530
}

#[inline(never)]
pub fn jump_state_797(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 797));
    49
}

#[inline(never)]
pub fn jump_state_798(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(30);
    ctx.phase = (ctx.phase + 90) & 0xFF;
    768
}

#[inline(never)]
pub fn jump_state_799(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(25);
    ctx.phase ^= 31 as u8;
    287
}

#[inline(never)]
pub fn jump_state_800(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[800 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1006
}

#[inline(never)]
pub fn jump_state_801(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 1 as f64 * 0.001;
    525
}

#[inline(never)]
pub fn jump_state_802(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5614 as i64);
    44
}

#[inline(never)]
pub fn jump_state_803(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(804);
    763
}

#[inline(never)]
pub fn jump_state_804(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 804));
    282
}

#[inline(never)]
pub fn jump_state_805(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(37);
    ctx.phase = (ctx.phase + 111) & 0xFF;
    1001
}

#[inline(never)]
pub fn jump_state_806(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(1);
    ctx.phase ^= 38 as u8;
    520
}

#[inline(never)]
pub fn jump_state_807(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[807 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    39
}

#[inline(never)]
pub fn jump_state_808(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 8 as f64 * 0.001;
    758
}

#[inline(never)]
pub fn jump_state_809(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5663 as i64);
    277
}

#[inline(never)]
pub fn jump_state_810(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(811);
    996
}

#[inline(never)]
pub fn jump_state_811(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 811));
    515
}

#[inline(never)]
pub fn jump_state_812(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(44);
    ctx.phase = (ctx.phase + 4) & 0xFF;
    34
}

#[inline(never)]
pub fn jump_state_813(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(8);
    ctx.phase ^= 45 as u8;
    753
}

#[inline(never)]
pub fn jump_state_814(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[814 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    272
}

#[inline(never)]
pub fn jump_state_815(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 15 as f64 * 0.001;
    991
}

#[inline(never)]
pub fn jump_state_816(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5712 as i64);
    510
}

#[inline(never)]
pub fn jump_state_817(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(818);
    29
}

#[inline(never)]
pub fn jump_state_818(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 818));
    748
}

#[inline(never)]
pub fn jump_state_819(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(51);
    ctx.phase = (ctx.phase + 25) & 0xFF;
    267
}

#[inline(never)]
pub fn jump_state_820(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(15);
    ctx.phase ^= 52 as u8;
    986
}

#[inline(never)]
pub fn jump_state_821(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[821 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    505
}

#[inline(never)]
pub fn jump_state_822(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 22 as f64 * 0.001;
    24
}

#[inline(never)]
pub fn jump_state_823(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5761 as i64);
    743
}

#[inline(never)]
pub fn jump_state_824(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(825);
    262
}

#[inline(never)]
pub fn jump_state_825(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 825));
    981
}

#[inline(never)]
pub fn jump_state_826(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(58);
    ctx.phase = (ctx.phase + 46) & 0xFF;
    500
}

#[inline(never)]
pub fn jump_state_827(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(22);
    ctx.phase ^= 59 as u8;
    19
}

#[inline(never)]
pub fn jump_state_828(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[828 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    738
}

#[inline(never)]
pub fn jump_state_829(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 29 as f64 * 0.001;
    257
}

#[inline(never)]
pub fn jump_state_830(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5810 as i64);
    976
}

#[inline(never)]
pub fn jump_state_831(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(832);
    495
}

#[inline(never)]
pub fn jump_state_832(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 832));
    14
}

#[inline(never)]
pub fn jump_state_833(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(65);
    ctx.phase = (ctx.phase + 67) & 0xFF;
    733
}

#[inline(never)]
pub fn jump_state_834(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(29);
    ctx.phase ^= 66 as u8;
    252
}

#[inline(never)]
pub fn jump_state_835(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[835 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    971
}

#[inline(never)]
pub fn jump_state_836(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 36 as f64 * 0.001;
    490
}

#[inline(never)]
pub fn jump_state_837(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5859 as i64);
    9
}

#[inline(never)]
pub fn jump_state_838(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(839);
    728
}

#[inline(never)]
pub fn jump_state_839(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 839));
    247
}

#[inline(never)]
pub fn jump_state_840(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(72);
    ctx.phase = (ctx.phase + 88) & 0xFF;
    966
}

#[inline(never)]
pub fn jump_state_841(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(5);
    ctx.phase ^= 73 as u8;
    485
}

#[inline(never)]
pub fn jump_state_842(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[842 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    4
}

#[inline(never)]
pub fn jump_state_843(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 43 as f64 * 0.001;
    723
}

#[inline(never)]
pub fn jump_state_844(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5908 as i64);
    242
}

#[inline(never)]
pub fn jump_state_845(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(846);
    961
}

#[inline(never)]
pub fn jump_state_846(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 846));
    480
}

#[inline(never)]
pub fn jump_state_847(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(79);
    ctx.phase = (ctx.phase + 109) & 0xFF;
    1199
}

#[inline(never)]
pub fn jump_state_848(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(12);
    ctx.phase ^= 80 as u8;
    718
}

#[inline(never)]
pub fn jump_state_849(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[849 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    237
}

#[inline(never)]
pub fn jump_state_850(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 50 as f64 * 0.001;
    956
}

#[inline(never)]
pub fn jump_state_851(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(5957 as i64);
    475
}

#[inline(never)]
pub fn jump_state_852(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(853);
    1194
}

#[inline(never)]
pub fn jump_state_853(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 853));
    713
}

#[inline(never)]
pub fn jump_state_854(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(86);
    ctx.phase = (ctx.phase + 2) & 0xFF;
    232
}

#[inline(never)]
pub fn jump_state_855(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(19);
    ctx.phase ^= 87 as u8;
    951
}

#[inline(never)]
pub fn jump_state_856(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[856 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    470
}

#[inline(never)]
pub fn jump_state_857(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 57 as f64 * 0.001;
    1189
}

#[inline(never)]
pub fn jump_state_858(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6006 as i64);
    708
}

#[inline(never)]
pub fn jump_state_859(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(860);
    227
}

#[inline(never)]
pub fn jump_state_860(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 860));
    946
}

#[inline(never)]
pub fn jump_state_861(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(93);
    ctx.phase = (ctx.phase + 23) & 0xFF;
    465
}

#[inline(never)]
pub fn jump_state_862(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(26);
    ctx.phase ^= 94 as u8;
    1184
}

#[inline(never)]
pub fn jump_state_863(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[863 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    703
}

#[inline(never)]
pub fn jump_state_864(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 64 as f64 * 0.001;
    222
}

#[inline(never)]
pub fn jump_state_865(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6055 as i64);
    941
}

#[inline(never)]
pub fn jump_state_866(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(867);
    460
}

#[inline(never)]
pub fn jump_state_867(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 867));
    1179
}

#[inline(never)]
pub fn jump_state_868(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(100);
    ctx.phase = (ctx.phase + 44) & 0xFF;
    698
}

#[inline(never)]
pub fn jump_state_869(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 101 as u8;
    217
}

#[inline(never)]
pub fn jump_state_870(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[870 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    936
}

#[inline(never)]
pub fn jump_state_871(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 71 as f64 * 0.001;
    455
}

#[inline(never)]
pub fn jump_state_872(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6104 as i64);
    1174
}

#[inline(never)]
pub fn jump_state_873(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(874);
    693
}

#[inline(never)]
pub fn jump_state_874(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 874));
    212
}

#[inline(never)]
pub fn jump_state_875(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(107);
    ctx.phase = (ctx.phase + 65) & 0xFF;
    931
}

#[inline(never)]
pub fn jump_state_876(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 108 as u8;
    450
}

#[inline(never)]
pub fn jump_state_877(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[877 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1169
}

#[inline(never)]
pub fn jump_state_878(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 78 as f64 * 0.001;
    688
}

#[inline(never)]
pub fn jump_state_879(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6153 as i64);
    207
}

#[inline(never)]
pub fn jump_state_880(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(881);
    926
}

#[inline(never)]
pub fn jump_state_881(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 881));
    445
}

#[inline(never)]
pub fn jump_state_882(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(114);
    ctx.phase = (ctx.phase + 86) & 0xFF;
    1164
}

#[inline(never)]
pub fn jump_state_883(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 115 as u8;
    683
}

#[inline(never)]
pub fn jump_state_884(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[884 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    202
}

#[inline(never)]
pub fn jump_state_885(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 85 as f64 * 0.001;
    921
}

#[inline(never)]
pub fn jump_state_886(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6202 as i64);
    440
}

#[inline(never)]
pub fn jump_state_887(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(888);
    1159
}

#[inline(never)]
pub fn jump_state_888(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 888));
    678
}

#[inline(never)]
pub fn jump_state_889(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(121);
    ctx.phase = (ctx.phase + 107) & 0xFF;
    197
}

#[inline(never)]
pub fn jump_state_890(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 122 as u8;
    916
}

#[inline(never)]
pub fn jump_state_891(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[891 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    435
}

#[inline(never)]
pub fn jump_state_892(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 92 as f64 * 0.001;
    1154
}

#[inline(never)]
pub fn jump_state_893(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6251 as i64);
    673
}

#[inline(never)]
pub fn jump_state_894(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(895);
    192
}

#[inline(never)]
pub fn jump_state_895(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 895));
    911
}

#[inline(never)]
pub fn jump_state_896(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(128);
    ctx.phase = (ctx.phase + 0) & 0xFF;
    430
}

#[inline(never)]
pub fn jump_state_897(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 129 as u8;
    1149
}

#[inline(never)]
pub fn jump_state_898(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[898 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    668
}

#[inline(never)]
pub fn jump_state_899(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 99 as f64 * 0.001;
    187
}

#[inline(never)]
pub fn jump_state_900(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6300 as i64);
    906
}

#[inline(never)]
pub fn jump_state_901(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(902);
    425
}

#[inline(never)]
pub fn jump_state_902(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 902));
    1144
}

#[inline(never)]
pub fn jump_state_903(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(135);
    ctx.phase = (ctx.phase + 21) & 0xFF;
    663
}

#[inline(never)]
pub fn jump_state_904(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 136 as u8;
    182
}

#[inline(never)]
pub fn jump_state_905(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[905 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    901
}

#[inline(never)]
pub fn jump_state_906(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 6 as f64 * 0.001;
    420
}

#[inline(never)]
pub fn jump_state_907(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6349 as i64);
    1139
}

#[inline(never)]
pub fn jump_state_908(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(909);
    658
}

#[inline(never)]
pub fn jump_state_909(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 909));
    177
}

#[inline(never)]
pub fn jump_state_910(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(142);
    ctx.phase = (ctx.phase + 42) & 0xFF;
    896
}

#[inline(never)]
pub fn jump_state_911(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 143 as u8;
    415
}

#[inline(never)]
pub fn jump_state_912(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[912 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1134
}

#[inline(never)]
pub fn jump_state_913(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 13 as f64 * 0.001;
    653
}

#[inline(never)]
pub fn jump_state_914(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6398 as i64);
    172
}

#[inline(never)]
pub fn jump_state_915(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(916);
    891
}

#[inline(never)]
pub fn jump_state_916(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 916));
    410
}

#[inline(never)]
pub fn jump_state_917(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(149);
    ctx.phase = (ctx.phase + 63) & 0xFF;
    1129
}

#[inline(never)]
pub fn jump_state_918(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 150 as u8;
    648
}

#[inline(never)]
pub fn jump_state_919(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[919 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    167
}

#[inline(never)]
pub fn jump_state_920(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 20 as f64 * 0.001;
    886
}

#[inline(never)]
pub fn jump_state_921(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6447 as i64);
    405
}

#[inline(never)]
pub fn jump_state_922(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(923);
    1124
}

#[inline(never)]
pub fn jump_state_923(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 923));
    643
}

#[inline(never)]
pub fn jump_state_924(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(156);
    ctx.phase = (ctx.phase + 84) & 0xFF;
    162
}

#[inline(never)]
pub fn jump_state_925(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 157 as u8;
    881
}

#[inline(never)]
pub fn jump_state_926(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[926 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    400
}

#[inline(never)]
pub fn jump_state_927(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 27 as f64 * 0.001;
    1119
}

#[inline(never)]
pub fn jump_state_928(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6496 as i64);
    638
}

#[inline(never)]
pub fn jump_state_929(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(930);
    157
}

#[inline(never)]
pub fn jump_state_930(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 930));
    876
}

#[inline(never)]
pub fn jump_state_931(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(163);
    ctx.phase = (ctx.phase + 105) & 0xFF;
    395
}

#[inline(never)]
pub fn jump_state_932(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 164 as u8;
    1114
}

#[inline(never)]
pub fn jump_state_933(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[933 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    633
}

#[inline(never)]
pub fn jump_state_934(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 34 as f64 * 0.001;
    152
}

#[inline(never)]
pub fn jump_state_935(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6545 as i64);
    871
}

#[inline(never)]
pub fn jump_state_936(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(937);
    390
}

#[inline(never)]
pub fn jump_state_937(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 937));
    1109
}

#[inline(never)]
pub fn jump_state_938(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(170);
    ctx.phase = (ctx.phase + 126) & 0xFF;
    628
}

#[inline(never)]
pub fn jump_state_939(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 171 as u8;
    147
}

#[inline(never)]
pub fn jump_state_940(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[940 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    866
}

#[inline(never)]
pub fn jump_state_941(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 41 as f64 * 0.001;
    385
}

#[inline(never)]
pub fn jump_state_942(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6594 as i64);
    1104
}

#[inline(never)]
pub fn jump_state_943(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(944);
    623
}

#[inline(never)]
pub fn jump_state_944(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 944));
    142
}

#[inline(never)]
pub fn jump_state_945(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(177);
    ctx.phase = (ctx.phase + 19) & 0xFF;
    861
}

#[inline(never)]
pub fn jump_state_946(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 178 as u8;
    380
}

#[inline(never)]
pub fn jump_state_947(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[947 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1099
}

#[inline(never)]
pub fn jump_state_948(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 48 as f64 * 0.001;
    618
}

#[inline(never)]
pub fn jump_state_949(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6643 as i64);
    137
}

#[inline(never)]
pub fn jump_state_950(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(951);
    856
}

#[inline(never)]
pub fn jump_state_951(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 951));
    375
}

#[inline(never)]
pub fn jump_state_952(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(184);
    ctx.phase = (ctx.phase + 40) & 0xFF;
    1094
}

#[inline(never)]
pub fn jump_state_953(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 185 as u8;
    613
}

#[inline(never)]
pub fn jump_state_954(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[954 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    132
}

#[inline(never)]
pub fn jump_state_955(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 55 as f64 * 0.001;
    851
}

#[inline(never)]
pub fn jump_state_956(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6692 as i64);
    370
}

#[inline(never)]
pub fn jump_state_957(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(958);
    1089
}

#[inline(never)]
pub fn jump_state_958(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 958));
    608
}

#[inline(never)]
pub fn jump_state_959(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(191);
    ctx.phase = (ctx.phase + 61) & 0xFF;
    127
}

#[inline(never)]
pub fn jump_state_960(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 192 as u8;
    846
}

#[inline(never)]
pub fn jump_state_961(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[961 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    365
}

#[inline(never)]
pub fn jump_state_962(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 62 as f64 * 0.001;
    1084
}

#[inline(never)]
pub fn jump_state_963(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6741 as i64);
    603
}

#[inline(never)]
pub fn jump_state_964(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(965);
    122
}

#[inline(never)]
pub fn jump_state_965(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 965));
    841
}

#[inline(never)]
pub fn jump_state_966(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(198);
    ctx.phase = (ctx.phase + 82) & 0xFF;
    360
}

#[inline(never)]
pub fn jump_state_967(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 199 as u8;
    1079
}

#[inline(never)]
pub fn jump_state_968(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[968 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    598
}

#[inline(never)]
pub fn jump_state_969(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 69 as f64 * 0.001;
    117
}

#[inline(never)]
pub fn jump_state_970(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6790 as i64);
    836
}

#[inline(never)]
pub fn jump_state_971(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(972);
    355
}

#[inline(never)]
pub fn jump_state_972(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 972));
    1074
}

#[inline(never)]
pub fn jump_state_973(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(205);
    ctx.phase = (ctx.phase + 103) & 0xFF;
    593
}

#[inline(never)]
pub fn jump_state_974(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 206 as u8;
    112
}

#[inline(never)]
pub fn jump_state_975(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[975 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    831
}

#[inline(never)]
pub fn jump_state_976(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 76 as f64 * 0.001;
    350
}

#[inline(never)]
pub fn jump_state_977(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6839 as i64);
    1069
}

#[inline(never)]
pub fn jump_state_978(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(979);
    588
}

#[inline(never)]
pub fn jump_state_979(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 979));
    107
}

#[inline(never)]
pub fn jump_state_980(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(212);
    ctx.phase = (ctx.phase + 124) & 0xFF;
    826
}

#[inline(never)]
pub fn jump_state_981(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 213 as u8;
    345
}

#[inline(never)]
pub fn jump_state_982(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[982 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1064
}

#[inline(never)]
pub fn jump_state_983(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 83 as f64 * 0.001;
    583
}

#[inline(never)]
pub fn jump_state_984(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6888 as i64);
    102
}

#[inline(never)]
pub fn jump_state_985(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(986);
    821
}

#[inline(never)]
pub fn jump_state_986(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 986));
    340
}

#[inline(never)]
pub fn jump_state_987(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(219);
    ctx.phase = (ctx.phase + 17) & 0xFF;
    1059
}

#[inline(never)]
pub fn jump_state_988(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(28);
    ctx.phase ^= 220 as u8;
    578
}

#[inline(never)]
pub fn jump_state_989(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[989 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    97
}

#[inline(never)]
pub fn jump_state_990(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 90 as f64 * 0.001;
    816
}

#[inline(never)]
pub fn jump_state_991(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6937 as i64);
    335
}

#[inline(never)]
pub fn jump_state_992(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(993);
    1054
}

#[inline(never)]
pub fn jump_state_993(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 993));
    573
}

#[inline(never)]
pub fn jump_state_994(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(226);
    ctx.phase = (ctx.phase + 38) & 0xFF;
    92
}

#[inline(never)]
pub fn jump_state_995(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(4);
    ctx.phase ^= 227 as u8;
    811
}

#[inline(never)]
pub fn jump_state_996(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[996 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    330
}

#[inline(never)]
pub fn jump_state_997(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 97 as f64 * 0.001;
    1049
}

#[inline(never)]
pub fn jump_state_998(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(6986 as i64);
    568
}

#[inline(never)]
pub fn jump_state_999(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1000);
    87
}

#[inline(never)]
pub fn jump_state_1000(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1000));
    806
}

#[inline(never)]
pub fn jump_state_1001(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(233);
    ctx.phase = (ctx.phase + 59) & 0xFF;
    325
}

#[inline(never)]
pub fn jump_state_1002(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(11);
    ctx.phase ^= 234 as u8;
    1044
}

#[inline(never)]
pub fn jump_state_1003(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1003 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    563
}

#[inline(never)]
pub fn jump_state_1004(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 4 as f64 * 0.001;
    82
}

#[inline(never)]
pub fn jump_state_1005(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7035 as i64);
    801
}

#[inline(never)]
pub fn jump_state_1006(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1007);
    320
}

#[inline(never)]
pub fn jump_state_1007(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1007));
    1039
}

#[inline(never)]
pub fn jump_state_1008(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(240);
    ctx.phase = (ctx.phase + 80) & 0xFF;
    558
}

#[inline(never)]
pub fn jump_state_1009(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(18);
    ctx.phase ^= 241 as u8;
    77
}

#[inline(never)]
pub fn jump_state_1010(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1010 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    796
}

#[inline(never)]
pub fn jump_state_1011(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 11 as f64 * 0.001;
    315
}

#[inline(never)]
pub fn jump_state_1012(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7084 as i64);
    1034
}

#[inline(never)]
pub fn jump_state_1013(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1014);
    553
}

#[inline(never)]
pub fn jump_state_1014(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1014));
    72
}

#[inline(never)]
pub fn jump_state_1015(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(247);
    ctx.phase = (ctx.phase + 101) & 0xFF;
    791
}

#[inline(never)]
pub fn jump_state_1016(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(25);
    ctx.phase ^= 248 as u8;
    310
}

#[inline(never)]
pub fn jump_state_1017(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1017 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1029
}

#[inline(never)]
pub fn jump_state_1018(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 18 as f64 * 0.001;
    548
}

#[inline(never)]
pub fn jump_state_1019(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7133 as i64);
    67
}

#[inline(never)]
pub fn jump_state_1020(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1021);
    786
}

#[inline(never)]
pub fn jump_state_1021(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1021));
    305
}

#[inline(never)]
pub fn jump_state_1022(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(254);
    ctx.phase = (ctx.phase + 122) & 0xFF;
    1024
}

#[inline(never)]
pub fn jump_state_1023(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(1);
    ctx.phase ^= 255 as u8;
    543
}

#[inline(never)]
pub fn jump_state_1024(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1024 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    62
}

#[inline(never)]
pub fn jump_state_1025(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 25 as f64 * 0.001;
    781
}

#[inline(never)]
pub fn jump_state_1026(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7182 as i64);
    300
}

#[inline(never)]
pub fn jump_state_1027(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1028);
    1019
}

#[inline(never)]
pub fn jump_state_1028(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1028));
    538
}

#[inline(never)]
pub fn jump_state_1029(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(5);
    ctx.phase = (ctx.phase + 15) & 0xFF;
    57
}

#[inline(never)]
pub fn jump_state_1030(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(8);
    ctx.phase ^= 6 as u8;
    776
}

#[inline(never)]
pub fn jump_state_1031(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1031 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    295
}

#[inline(never)]
pub fn jump_state_1032(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 32 as f64 * 0.001;
    1014
}

#[inline(never)]
pub fn jump_state_1033(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7231 as i64);
    533
}

#[inline(never)]
pub fn jump_state_1034(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1035);
    52
}

#[inline(never)]
pub fn jump_state_1035(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1035));
    771
}

#[inline(never)]
pub fn jump_state_1036(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(12);
    ctx.phase = (ctx.phase + 36) & 0xFF;
    290
}

#[inline(never)]
pub fn jump_state_1037(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(15);
    ctx.phase ^= 13 as u8;
    1009
}

#[inline(never)]
pub fn jump_state_1038(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1038 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    528
}

#[inline(never)]
pub fn jump_state_1039(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 39 as f64 * 0.001;
    47
}

#[inline(never)]
pub fn jump_state_1040(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7280 as i64);
    766
}

#[inline(never)]
pub fn jump_state_1041(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1042);
    285
}

#[inline(never)]
pub fn jump_state_1042(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1042));
    1004
}

#[inline(never)]
pub fn jump_state_1043(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(19);
    ctx.phase = (ctx.phase + 57) & 0xFF;
    523
}

#[inline(never)]
pub fn jump_state_1044(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(22);
    ctx.phase ^= 20 as u8;
    42
}

#[inline(never)]
pub fn jump_state_1045(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1045 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    761
}

#[inline(never)]
pub fn jump_state_1046(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 46 as f64 * 0.001;
    280
}

#[inline(never)]
pub fn jump_state_1047(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7329 as i64);
    999
}

#[inline(never)]
pub fn jump_state_1048(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1049);
    518
}

#[inline(never)]
pub fn jump_state_1049(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1049));
    37
}

#[inline(never)]
pub fn jump_state_1050(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(26);
    ctx.phase = (ctx.phase + 78) & 0xFF;
    756
}

#[inline(never)]
pub fn jump_state_1051(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(29);
    ctx.phase ^= 27 as u8;
    275
}

#[inline(never)]
pub fn jump_state_1052(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1052 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    994
}

#[inline(never)]
pub fn jump_state_1053(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 53 as f64 * 0.001;
    513
}

#[inline(never)]
pub fn jump_state_1054(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7378 as i64);
    32
}

#[inline(never)]
pub fn jump_state_1055(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1056);
    751
}

#[inline(never)]
pub fn jump_state_1056(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1056));
    270
}

#[inline(never)]
pub fn jump_state_1057(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(33);
    ctx.phase = (ctx.phase + 99) & 0xFF;
    989
}

#[inline(never)]
pub fn jump_state_1058(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(5);
    ctx.phase ^= 34 as u8;
    508
}

#[inline(never)]
pub fn jump_state_1059(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1059 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    27
}

#[inline(never)]
pub fn jump_state_1060(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 60 as f64 * 0.001;
    746
}

#[inline(never)]
pub fn jump_state_1061(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7427 as i64);
    265
}

#[inline(never)]
pub fn jump_state_1062(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1063);
    984
}

#[inline(never)]
pub fn jump_state_1063(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1063));
    503
}

#[inline(never)]
pub fn jump_state_1064(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(40);
    ctx.phase = (ctx.phase + 120) & 0xFF;
    22
}

#[inline(never)]
pub fn jump_state_1065(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(12);
    ctx.phase ^= 41 as u8;
    741
}

#[inline(never)]
pub fn jump_state_1066(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1066 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    260
}

#[inline(never)]
pub fn jump_state_1067(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 67 as f64 * 0.001;
    979
}

#[inline(never)]
pub fn jump_state_1068(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7476 as i64);
    498
}

#[inline(never)]
pub fn jump_state_1069(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1070);
    17
}

#[inline(never)]
pub fn jump_state_1070(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1070));
    736
}

#[inline(never)]
pub fn jump_state_1071(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(47);
    ctx.phase = (ctx.phase + 13) & 0xFF;
    255
}

#[inline(never)]
pub fn jump_state_1072(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(19);
    ctx.phase ^= 48 as u8;
    974
}

#[inline(never)]
pub fn jump_state_1073(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1073 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    493
}

#[inline(never)]
pub fn jump_state_1074(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 74 as f64 * 0.001;
    12
}

#[inline(never)]
pub fn jump_state_1075(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7525 as i64);
    731
}

#[inline(never)]
pub fn jump_state_1076(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1077);
    250
}

#[inline(never)]
pub fn jump_state_1077(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1077));
    969
}

#[inline(never)]
pub fn jump_state_1078(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(54);
    ctx.phase = (ctx.phase + 34) & 0xFF;
    488
}

#[inline(never)]
pub fn jump_state_1079(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(26);
    ctx.phase ^= 55 as u8;
    7
}

#[inline(never)]
pub fn jump_state_1080(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1080 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    726
}

#[inline(never)]
pub fn jump_state_1081(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 81 as f64 * 0.001;
    245
}

#[inline(never)]
pub fn jump_state_1082(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7574 as i64);
    964
}

#[inline(never)]
pub fn jump_state_1083(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1084);
    483
}

#[inline(never)]
pub fn jump_state_1084(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1084));
    2
}

#[inline(never)]
pub fn jump_state_1085(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(61);
    ctx.phase = (ctx.phase + 55) & 0xFF;
    721
}

#[inline(never)]
pub fn jump_state_1086(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(2);
    ctx.phase ^= 62 as u8;
    240
}

#[inline(never)]
pub fn jump_state_1087(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1087 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    959
}

#[inline(never)]
pub fn jump_state_1088(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 88 as f64 * 0.001;
    478
}

#[inline(never)]
pub fn jump_state_1089(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7623 as i64);
    1197
}

#[inline(never)]
pub fn jump_state_1090(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1091);
    716
}

#[inline(never)]
pub fn jump_state_1091(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1091));
    235
}

#[inline(never)]
pub fn jump_state_1092(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(68);
    ctx.phase = (ctx.phase + 76) & 0xFF;
    954
}

#[inline(never)]
pub fn jump_state_1093(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(9);
    ctx.phase ^= 69 as u8;
    473
}

#[inline(never)]
pub fn jump_state_1094(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1094 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1192
}

#[inline(never)]
pub fn jump_state_1095(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 95 as f64 * 0.001;
    711
}

#[inline(never)]
pub fn jump_state_1096(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7672 as i64);
    230
}

#[inline(never)]
pub fn jump_state_1097(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1098);
    949
}

#[inline(never)]
pub fn jump_state_1098(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1098));
    468
}

#[inline(never)]
pub fn jump_state_1099(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(75);
    ctx.phase = (ctx.phase + 97) & 0xFF;
    1187
}

#[inline(never)]
pub fn jump_state_1100(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(16);
    ctx.phase ^= 76 as u8;
    706
}

#[inline(never)]
pub fn jump_state_1101(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1101 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    225
}

#[inline(never)]
pub fn jump_state_1102(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 2 as f64 * 0.001;
    944
}

#[inline(never)]
pub fn jump_state_1103(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7721 as i64);
    463
}

#[inline(never)]
pub fn jump_state_1104(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1105);
    1182
}

#[inline(never)]
pub fn jump_state_1105(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1105));
    701
}

#[inline(never)]
pub fn jump_state_1106(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(82);
    ctx.phase = (ctx.phase + 118) & 0xFF;
    220
}

#[inline(never)]
pub fn jump_state_1107(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(23);
    ctx.phase ^= 83 as u8;
    939
}

#[inline(never)]
pub fn jump_state_1108(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1108 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    458
}

#[inline(never)]
pub fn jump_state_1109(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 9 as f64 * 0.001;
    1177
}

#[inline(never)]
pub fn jump_state_1110(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7770 as i64);
    696
}

#[inline(never)]
pub fn jump_state_1111(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1112);
    215
}

#[inline(never)]
pub fn jump_state_1112(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1112));
    934
}

#[inline(never)]
pub fn jump_state_1113(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(89);
    ctx.phase = (ctx.phase + 11) & 0xFF;
    453
}

#[inline(never)]
pub fn jump_state_1114(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(30);
    ctx.phase ^= 90 as u8;
    1172
}

#[inline(never)]
pub fn jump_state_1115(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1115 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    691
}

#[inline(never)]
pub fn jump_state_1116(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 16 as f64 * 0.001;
    210
}

#[inline(never)]
pub fn jump_state_1117(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7819 as i64);
    929
}

#[inline(never)]
pub fn jump_state_1118(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1119);
    448
}

#[inline(never)]
pub fn jump_state_1119(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1119));
    1167
}

#[inline(never)]
pub fn jump_state_1120(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(96);
    ctx.phase = (ctx.phase + 32) & 0xFF;
    686
}

#[inline(never)]
pub fn jump_state_1121(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(6);
    ctx.phase ^= 97 as u8;
    205
}

#[inline(never)]
pub fn jump_state_1122(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1122 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    924
}

#[inline(never)]
pub fn jump_state_1123(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 23 as f64 * 0.001;
    443
}

#[inline(never)]
pub fn jump_state_1124(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7868 as i64);
    1162
}

#[inline(never)]
pub fn jump_state_1125(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1126);
    681
}

#[inline(never)]
pub fn jump_state_1126(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1126));
    200
}

#[inline(never)]
pub fn jump_state_1127(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(103);
    ctx.phase = (ctx.phase + 53) & 0xFF;
    919
}

#[inline(never)]
pub fn jump_state_1128(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(13);
    ctx.phase ^= 104 as u8;
    438
}

#[inline(never)]
pub fn jump_state_1129(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1129 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1157
}

#[inline(never)]
pub fn jump_state_1130(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 30 as f64 * 0.001;
    676
}

#[inline(never)]
pub fn jump_state_1131(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7917 as i64);
    195
}

#[inline(never)]
pub fn jump_state_1132(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1133);
    914
}

#[inline(never)]
pub fn jump_state_1133(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1133));
    433
}

#[inline(never)]
pub fn jump_state_1134(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(110);
    ctx.phase = (ctx.phase + 74) & 0xFF;
    1152
}

#[inline(never)]
pub fn jump_state_1135(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(20);
    ctx.phase ^= 111 as u8;
    671
}

#[inline(never)]
pub fn jump_state_1136(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1136 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    190
}

#[inline(never)]
pub fn jump_state_1137(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 37 as f64 * 0.001;
    909
}

#[inline(never)]
pub fn jump_state_1138(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(7966 as i64);
    428
}

#[inline(never)]
pub fn jump_state_1139(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1140);
    1147
}

#[inline(never)]
pub fn jump_state_1140(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1140));
    666
}

#[inline(never)]
pub fn jump_state_1141(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(117);
    ctx.phase = (ctx.phase + 95) & 0xFF;
    185
}

#[inline(never)]
pub fn jump_state_1142(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(27);
    ctx.phase ^= 118 as u8;
    904
}

#[inline(never)]
pub fn jump_state_1143(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1143 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    423
}

#[inline(never)]
pub fn jump_state_1144(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 44 as f64 * 0.001;
    1142
}

#[inline(never)]
pub fn jump_state_1145(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8015 as i64);
    661
}

#[inline(never)]
pub fn jump_state_1146(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1147);
    180
}

#[inline(never)]
pub fn jump_state_1147(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1147));
    899
}

#[inline(never)]
pub fn jump_state_1148(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(124);
    ctx.phase = (ctx.phase + 116) & 0xFF;
    418
}

#[inline(never)]
pub fn jump_state_1149(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(3);
    ctx.phase ^= 125 as u8;
    1137
}

#[inline(never)]
pub fn jump_state_1150(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1150 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    656
}

#[inline(never)]
pub fn jump_state_1151(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 51 as f64 * 0.001;
    175
}

#[inline(never)]
pub fn jump_state_1152(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8064 as i64);
    894
}

#[inline(never)]
pub fn jump_state_1153(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1154);
    413
}

#[inline(never)]
pub fn jump_state_1154(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1154));
    1132
}

#[inline(never)]
pub fn jump_state_1155(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(131);
    ctx.phase = (ctx.phase + 9) & 0xFF;
    651
}

#[inline(never)]
pub fn jump_state_1156(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(10);
    ctx.phase ^= 132 as u8;
    170
}

#[inline(never)]
pub fn jump_state_1157(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1157 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    889
}

#[inline(never)]
pub fn jump_state_1158(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 58 as f64 * 0.001;
    408
}

#[inline(never)]
pub fn jump_state_1159(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8113 as i64);
    1127
}

#[inline(never)]
pub fn jump_state_1160(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1161);
    646
}

#[inline(never)]
pub fn jump_state_1161(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1161));
    165
}

#[inline(never)]
pub fn jump_state_1162(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(138);
    ctx.phase = (ctx.phase + 30) & 0xFF;
    884
}

#[inline(never)]
pub fn jump_state_1163(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(17);
    ctx.phase ^= 139 as u8;
    403
}

#[inline(never)]
pub fn jump_state_1164(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1164 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1122
}

#[inline(never)]
pub fn jump_state_1165(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 65 as f64 * 0.001;
    641
}

#[inline(never)]
pub fn jump_state_1166(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8162 as i64);
    160
}

#[inline(never)]
pub fn jump_state_1167(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1168);
    879
}

#[inline(never)]
pub fn jump_state_1168(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1168));
    398
}

#[inline(never)]
pub fn jump_state_1169(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(145);
    ctx.phase = (ctx.phase + 51) & 0xFF;
    1117
}

#[inline(never)]
pub fn jump_state_1170(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(24);
    ctx.phase ^= 146 as u8;
    636
}

#[inline(never)]
pub fn jump_state_1171(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1171 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    155
}

#[inline(never)]
pub fn jump_state_1172(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 72 as f64 * 0.001;
    874
}

#[inline(never)]
pub fn jump_state_1173(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8211 as i64);
    393
}

#[inline(never)]
pub fn jump_state_1174(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1175);
    1112
}

#[inline(never)]
pub fn jump_state_1175(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1175));
    631
}

#[inline(never)]
pub fn jump_state_1176(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(152);
    ctx.phase = (ctx.phase + 72) & 0xFF;
    150
}

#[inline(never)]
pub fn jump_state_1177(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(31);
    ctx.phase ^= 153 as u8;
    869
}

#[inline(never)]
pub fn jump_state_1178(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1178 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    388
}

#[inline(never)]
pub fn jump_state_1179(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 79 as f64 * 0.001;
    1107
}

#[inline(never)]
pub fn jump_state_1180(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8260 as i64);
    626
}

#[inline(never)]
pub fn jump_state_1181(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1182);
    145
}

#[inline(never)]
pub fn jump_state_1182(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1182));
    864
}

#[inline(never)]
pub fn jump_state_1183(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(159);
    ctx.phase = (ctx.phase + 93) & 0xFF;
    383
}

#[inline(never)]
pub fn jump_state_1184(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(7);
    ctx.phase ^= 160 as u8;
    1102
}

#[inline(never)]
pub fn jump_state_1185(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1185 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    621
}

#[inline(never)]
pub fn jump_state_1186(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 86 as f64 * 0.001;
    140
}

#[inline(never)]
pub fn jump_state_1187(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8309 as i64);
    859
}

#[inline(never)]
pub fn jump_state_1188(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1189);
    378
}

#[inline(never)]
pub fn jump_state_1189(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1189));
    1097
}

#[inline(never)]
pub fn jump_state_1190(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(166);
    ctx.phase = (ctx.phase + 114) & 0xFF;
    616
}

#[inline(never)]
pub fn jump_state_1191(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(14);
    ctx.phase ^= 167 as u8;
    135
}

#[inline(never)]
pub fn jump_state_1192(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1192 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    854
}

#[inline(never)]
pub fn jump_state_1193(ctx: &mut SchedulerContext) -> u32 {
    ctx.residual = ctx.residual * 0.999 + 93 as f64 * 0.001;
    373
}

#[inline(never)]
pub fn jump_state_1194(ctx: &mut SchedulerContext) -> u32 {
    ctx.wave_delta = ctx.wave_delta.wrapping_add(8358 as i64);
    1092
}

#[inline(never)]
pub fn jump_state_1195(ctx: &mut SchedulerContext) -> u32 {
    ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1196);
    611
}

#[inline(never)]
pub fn jump_state_1196(ctx: &mut SchedulerContext) -> u32 {
    core::hint::black_box((ctx.tick_count, ctx.entropy, 1196));
    130
}

#[inline(never)]
pub fn jump_state_1197(ctx: &mut SchedulerContext) -> u32 {
    ctx.tick_count = ctx.tick_count.wrapping_add(173);
    ctx.phase = (ctx.phase + 7) & 0xFF;
    849
}

#[inline(never)]
pub fn jump_state_1198(ctx: &mut SchedulerContext) -> u32 {
    ctx.entropy = ctx.entropy.rotate_left(21);
    ctx.phase ^= 174 as u8;
    368
}

#[inline(never)]
pub fn jump_state_1199(ctx: &mut SchedulerContext) -> u32 {
    if !ctx.input_buffer.is_empty() {
        let b = ctx.input_buffer[1199 % ctx.input_buffer.len()];
        ctx.entropy ^= b as u64;
    }
    1087
}

pub static JUMP_TABLE: [JumpFn; 1200] = [
    jump_state_0,
    jump_state_1,
    jump_state_2,
    jump_state_3,
    jump_state_4,
    jump_state_5,
    jump_state_6,
    jump_state_7,
    jump_state_8,
    jump_state_9,
    jump_state_10,
    jump_state_11,
    jump_state_12,
    jump_state_13,
    jump_state_14,
    jump_state_15,
    jump_state_16,
    jump_state_17,
    jump_state_18,
    jump_state_19,
    jump_state_20,
    jump_state_21,
    jump_state_22,
    jump_state_23,
    jump_state_24,
    jump_state_25,
    jump_state_26,
    jump_state_27,
    jump_state_28,
    jump_state_29,
    jump_state_30,
    jump_state_31,
    jump_state_32,
    jump_state_33,
    jump_state_34,
    jump_state_35,
    jump_state_36,
    jump_state_37,
    jump_state_38,
    jump_state_39,
    jump_state_40,
    jump_state_41,
    jump_state_42,
    jump_state_43,
    jump_state_44,
    jump_state_45,
    jump_state_46,
    jump_state_47,
    jump_state_48,
    jump_state_49,
    jump_state_50,
    jump_state_51,
    jump_state_52,
    jump_state_53,
    jump_state_54,
    jump_state_55,
    jump_state_56,
    jump_state_57,
    jump_state_58,
    jump_state_59,
    jump_state_60,
    jump_state_61,
    jump_state_62,
    jump_state_63,
    jump_state_64,
    jump_state_65,
    jump_state_66,
    jump_state_67,
    jump_state_68,
    jump_state_69,
    jump_state_70,
    jump_state_71,
    jump_state_72,
    jump_state_73,
    jump_state_74,
    jump_state_75,
    jump_state_76,
    jump_state_77,
    jump_state_78,
    jump_state_79,
    jump_state_80,
    jump_state_81,
    jump_state_82,
    jump_state_83,
    jump_state_84,
    jump_state_85,
    jump_state_86,
    jump_state_87,
    jump_state_88,
    jump_state_89,
    jump_state_90,
    jump_state_91,
    jump_state_92,
    jump_state_93,
    jump_state_94,
    jump_state_95,
    jump_state_96,
    jump_state_97,
    jump_state_98,
    jump_state_99,
    jump_state_100,
    jump_state_101,
    jump_state_102,
    jump_state_103,
    jump_state_104,
    jump_state_105,
    jump_state_106,
    jump_state_107,
    jump_state_108,
    jump_state_109,
    jump_state_110,
    jump_state_111,
    jump_state_112,
    jump_state_113,
    jump_state_114,
    jump_state_115,
    jump_state_116,
    jump_state_117,
    jump_state_118,
    jump_state_119,
    jump_state_120,
    jump_state_121,
    jump_state_122,
    jump_state_123,
    jump_state_124,
    jump_state_125,
    jump_state_126,
    jump_state_127,
    jump_state_128,
    jump_state_129,
    jump_state_130,
    jump_state_131,
    jump_state_132,
    jump_state_133,
    jump_state_134,
    jump_state_135,
    jump_state_136,
    jump_state_137,
    jump_state_138,
    jump_state_139,
    jump_state_140,
    jump_state_141,
    jump_state_142,
    jump_state_143,
    jump_state_144,
    jump_state_145,
    jump_state_146,
    jump_state_147,
    jump_state_148,
    jump_state_149,
    jump_state_150,
    jump_state_151,
    jump_state_152,
    jump_state_153,
    jump_state_154,
    jump_state_155,
    jump_state_156,
    jump_state_157,
    jump_state_158,
    jump_state_159,
    jump_state_160,
    jump_state_161,
    jump_state_162,
    jump_state_163,
    jump_state_164,
    jump_state_165,
    jump_state_166,
    jump_state_167,
    jump_state_168,
    jump_state_169,
    jump_state_170,
    jump_state_171,
    jump_state_172,
    jump_state_173,
    jump_state_174,
    jump_state_175,
    jump_state_176,
    jump_state_177,
    jump_state_178,
    jump_state_179,
    jump_state_180,
    jump_state_181,
    jump_state_182,
    jump_state_183,
    jump_state_184,
    jump_state_185,
    jump_state_186,
    jump_state_187,
    jump_state_188,
    jump_state_189,
    jump_state_190,
    jump_state_191,
    jump_state_192,
    jump_state_193,
    jump_state_194,
    jump_state_195,
    jump_state_196,
    jump_state_197,
    jump_state_198,
    jump_state_199,
    jump_state_200,
    jump_state_201,
    jump_state_202,
    jump_state_203,
    jump_state_204,
    jump_state_205,
    jump_state_206,
    jump_state_207,
    jump_state_208,
    jump_state_209,
    jump_state_210,
    jump_state_211,
    jump_state_212,
    jump_state_213,
    jump_state_214,
    jump_state_215,
    jump_state_216,
    jump_state_217,
    jump_state_218,
    jump_state_219,
    jump_state_220,
    jump_state_221,
    jump_state_222,
    jump_state_223,
    jump_state_224,
    jump_state_225,
    jump_state_226,
    jump_state_227,
    jump_state_228,
    jump_state_229,
    jump_state_230,
    jump_state_231,
    jump_state_232,
    jump_state_233,
    jump_state_234,
    jump_state_235,
    jump_state_236,
    jump_state_237,
    jump_state_238,
    jump_state_239,
    jump_state_240,
    jump_state_241,
    jump_state_242,
    jump_state_243,
    jump_state_244,
    jump_state_245,
    jump_state_246,
    jump_state_247,
    jump_state_248,
    jump_state_249,
    jump_state_250,
    jump_state_251,
    jump_state_252,
    jump_state_253,
    jump_state_254,
    jump_state_255,
    jump_state_256,
    jump_state_257,
    jump_state_258,
    jump_state_259,
    jump_state_260,
    jump_state_261,
    jump_state_262,
    jump_state_263,
    jump_state_264,
    jump_state_265,
    jump_state_266,
    jump_state_267,
    jump_state_268,
    jump_state_269,
    jump_state_270,
    jump_state_271,
    jump_state_272,
    jump_state_273,
    jump_state_274,
    jump_state_275,
    jump_state_276,
    jump_state_277,
    jump_state_278,
    jump_state_279,
    jump_state_280,
    jump_state_281,
    jump_state_282,
    jump_state_283,
    jump_state_284,
    jump_state_285,
    jump_state_286,
    jump_state_287,
    jump_state_288,
    jump_state_289,
    jump_state_290,
    jump_state_291,
    jump_state_292,
    jump_state_293,
    jump_state_294,
    jump_state_295,
    jump_state_296,
    jump_state_297,
    jump_state_298,
    jump_state_299,
    jump_state_300,
    jump_state_301,
    jump_state_302,
    jump_state_303,
    jump_state_304,
    jump_state_305,
    jump_state_306,
    jump_state_307,
    jump_state_308,
    jump_state_309,
    jump_state_310,
    jump_state_311,
    jump_state_312,
    jump_state_313,
    jump_state_314,
    jump_state_315,
    jump_state_316,
    jump_state_317,
    jump_state_318,
    jump_state_319,
    jump_state_320,
    jump_state_321,
    jump_state_322,
    jump_state_323,
    jump_state_324,
    jump_state_325,
    jump_state_326,
    jump_state_327,
    jump_state_328,
    jump_state_329,
    jump_state_330,
    jump_state_331,
    jump_state_332,
    jump_state_333,
    jump_state_334,
    jump_state_335,
    jump_state_336,
    jump_state_337,
    jump_state_338,
    jump_state_339,
    jump_state_340,
    jump_state_341,
    jump_state_342,
    jump_state_343,
    jump_state_344,
    jump_state_345,
    jump_state_346,
    jump_state_347,
    jump_state_348,
    jump_state_349,
    jump_state_350,
    jump_state_351,
    jump_state_352,
    jump_state_353,
    jump_state_354,
    jump_state_355,
    jump_state_356,
    jump_state_357,
    jump_state_358,
    jump_state_359,
    jump_state_360,
    jump_state_361,
    jump_state_362,
    jump_state_363,
    jump_state_364,
    jump_state_365,
    jump_state_366,
    jump_state_367,
    jump_state_368,
    jump_state_369,
    jump_state_370,
    jump_state_371,
    jump_state_372,
    jump_state_373,
    jump_state_374,
    jump_state_375,
    jump_state_376,
    jump_state_377,
    jump_state_378,
    jump_state_379,
    jump_state_380,
    jump_state_381,
    jump_state_382,
    jump_state_383,
    jump_state_384,
    jump_state_385,
    jump_state_386,
    jump_state_387,
    jump_state_388,
    jump_state_389,
    jump_state_390,
    jump_state_391,
    jump_state_392,
    jump_state_393,
    jump_state_394,
    jump_state_395,
    jump_state_396,
    jump_state_397,
    jump_state_398,
    jump_state_399,
    jump_state_400,
    jump_state_401,
    jump_state_402,
    jump_state_403,
    jump_state_404,
    jump_state_405,
    jump_state_406,
    jump_state_407,
    jump_state_408,
    jump_state_409,
    jump_state_410,
    jump_state_411,
    jump_state_412,
    jump_state_413,
    jump_state_414,
    jump_state_415,
    jump_state_416,
    jump_state_417,
    jump_state_418,
    jump_state_419,
    jump_state_420,
    jump_state_421,
    jump_state_422,
    jump_state_423,
    jump_state_424,
    jump_state_425,
    jump_state_426,
    jump_state_427,
    jump_state_428,
    jump_state_429,
    jump_state_430,
    jump_state_431,
    jump_state_432,
    jump_state_433,
    jump_state_434,
    jump_state_435,
    jump_state_436,
    jump_state_437,
    jump_state_438,
    jump_state_439,
    jump_state_440,
    jump_state_441,
    jump_state_442,
    jump_state_443,
    jump_state_444,
    jump_state_445,
    jump_state_446,
    jump_state_447,
    jump_state_448,
    jump_state_449,
    jump_state_450,
    jump_state_451,
    jump_state_452,
    jump_state_453,
    jump_state_454,
    jump_state_455,
    jump_state_456,
    jump_state_457,
    jump_state_458,
    jump_state_459,
    jump_state_460,
    jump_state_461,
    jump_state_462,
    jump_state_463,
    jump_state_464,
    jump_state_465,
    jump_state_466,
    jump_state_467,
    jump_state_468,
    jump_state_469,
    jump_state_470,
    jump_state_471,
    jump_state_472,
    jump_state_473,
    jump_state_474,
    jump_state_475,
    jump_state_476,
    jump_state_477,
    jump_state_478,
    jump_state_479,
    jump_state_480,
    jump_state_481,
    jump_state_482,
    jump_state_483,
    jump_state_484,
    jump_state_485,
    jump_state_486,
    jump_state_487,
    jump_state_488,
    jump_state_489,
    jump_state_490,
    jump_state_491,
    jump_state_492,
    jump_state_493,
    jump_state_494,
    jump_state_495,
    jump_state_496,
    jump_state_497,
    jump_state_498,
    jump_state_499,
    jump_state_500,
    jump_state_501,
    jump_state_502,
    jump_state_503,
    jump_state_504,
    jump_state_505,
    jump_state_506,
    jump_state_507,
    jump_state_508,
    jump_state_509,
    jump_state_510,
    jump_state_511,
    jump_state_512,
    jump_state_513,
    jump_state_514,
    jump_state_515,
    jump_state_516,
    jump_state_517,
    jump_state_518,
    jump_state_519,
    jump_state_520,
    jump_state_521,
    jump_state_522,
    jump_state_523,
    jump_state_524,
    jump_state_525,
    jump_state_526,
    jump_state_527,
    jump_state_528,
    jump_state_529,
    jump_state_530,
    jump_state_531,
    jump_state_532,
    jump_state_533,
    jump_state_534,
    jump_state_535,
    jump_state_536,
    jump_state_537,
    jump_state_538,
    jump_state_539,
    jump_state_540,
    jump_state_541,
    jump_state_542,
    jump_state_543,
    jump_state_544,
    jump_state_545,
    jump_state_546,
    jump_state_547,
    jump_state_548,
    jump_state_549,
    jump_state_550,
    jump_state_551,
    jump_state_552,
    jump_state_553,
    jump_state_554,
    jump_state_555,
    jump_state_556,
    jump_state_557,
    jump_state_558,
    jump_state_559,
    jump_state_560,
    jump_state_561,
    jump_state_562,
    jump_state_563,
    jump_state_564,
    jump_state_565,
    jump_state_566,
    jump_state_567,
    jump_state_568,
    jump_state_569,
    jump_state_570,
    jump_state_571,
    jump_state_572,
    jump_state_573,
    jump_state_574,
    jump_state_575,
    jump_state_576,
    jump_state_577,
    jump_state_578,
    jump_state_579,
    jump_state_580,
    jump_state_581,
    jump_state_582,
    jump_state_583,
    jump_state_584,
    jump_state_585,
    jump_state_586,
    jump_state_587,
    jump_state_588,
    jump_state_589,
    jump_state_590,
    jump_state_591,
    jump_state_592,
    jump_state_593,
    jump_state_594,
    jump_state_595,
    jump_state_596,
    jump_state_597,
    jump_state_598,
    jump_state_599,
    jump_state_600,
    jump_state_601,
    jump_state_602,
    jump_state_603,
    jump_state_604,
    jump_state_605,
    jump_state_606,
    jump_state_607,
    jump_state_608,
    jump_state_609,
    jump_state_610,
    jump_state_611,
    jump_state_612,
    jump_state_613,
    jump_state_614,
    jump_state_615,
    jump_state_616,
    jump_state_617,
    jump_state_618,
    jump_state_619,
    jump_state_620,
    jump_state_621,
    jump_state_622,
    jump_state_623,
    jump_state_624,
    jump_state_625,
    jump_state_626,
    jump_state_627,
    jump_state_628,
    jump_state_629,
    jump_state_630,
    jump_state_631,
    jump_state_632,
    jump_state_633,
    jump_state_634,
    jump_state_635,
    jump_state_636,
    jump_state_637,
    jump_state_638,
    jump_state_639,
    jump_state_640,
    jump_state_641,
    jump_state_642,
    jump_state_643,
    jump_state_644,
    jump_state_645,
    jump_state_646,
    jump_state_647,
    jump_state_648,
    jump_state_649,
    jump_state_650,
    jump_state_651,
    jump_state_652,
    jump_state_653,
    jump_state_654,
    jump_state_655,
    jump_state_656,
    jump_state_657,
    jump_state_658,
    jump_state_659,
    jump_state_660,
    jump_state_661,
    jump_state_662,
    jump_state_663,
    jump_state_664,
    jump_state_665,
    jump_state_666,
    jump_state_667,
    jump_state_668,
    jump_state_669,
    jump_state_670,
    jump_state_671,
    jump_state_672,
    jump_state_673,
    jump_state_674,
    jump_state_675,
    jump_state_676,
    jump_state_677,
    jump_state_678,
    jump_state_679,
    jump_state_680,
    jump_state_681,
    jump_state_682,
    jump_state_683,
    jump_state_684,
    jump_state_685,
    jump_state_686,
    jump_state_687,
    jump_state_688,
    jump_state_689,
    jump_state_690,
    jump_state_691,
    jump_state_692,
    jump_state_693,
    jump_state_694,
    jump_state_695,
    jump_state_696,
    jump_state_697,
    jump_state_698,
    jump_state_699,
    jump_state_700,
    jump_state_701,
    jump_state_702,
    jump_state_703,
    jump_state_704,
    jump_state_705,
    jump_state_706,
    jump_state_707,
    jump_state_708,
    jump_state_709,
    jump_state_710,
    jump_state_711,
    jump_state_712,
    jump_state_713,
    jump_state_714,
    jump_state_715,
    jump_state_716,
    jump_state_717,
    jump_state_718,
    jump_state_719,
    jump_state_720,
    jump_state_721,
    jump_state_722,
    jump_state_723,
    jump_state_724,
    jump_state_725,
    jump_state_726,
    jump_state_727,
    jump_state_728,
    jump_state_729,
    jump_state_730,
    jump_state_731,
    jump_state_732,
    jump_state_733,
    jump_state_734,
    jump_state_735,
    jump_state_736,
    jump_state_737,
    jump_state_738,
    jump_state_739,
    jump_state_740,
    jump_state_741,
    jump_state_742,
    jump_state_743,
    jump_state_744,
    jump_state_745,
    jump_state_746,
    jump_state_747,
    jump_state_748,
    jump_state_749,
    jump_state_750,
    jump_state_751,
    jump_state_752,
    jump_state_753,
    jump_state_754,
    jump_state_755,
    jump_state_756,
    jump_state_757,
    jump_state_758,
    jump_state_759,
    jump_state_760,
    jump_state_761,
    jump_state_762,
    jump_state_763,
    jump_state_764,
    jump_state_765,
    jump_state_766,
    jump_state_767,
    jump_state_768,
    jump_state_769,
    jump_state_770,
    jump_state_771,
    jump_state_772,
    jump_state_773,
    jump_state_774,
    jump_state_775,
    jump_state_776,
    jump_state_777,
    jump_state_778,
    jump_state_779,
    jump_state_780,
    jump_state_781,
    jump_state_782,
    jump_state_783,
    jump_state_784,
    jump_state_785,
    jump_state_786,
    jump_state_787,
    jump_state_788,
    jump_state_789,
    jump_state_790,
    jump_state_791,
    jump_state_792,
    jump_state_793,
    jump_state_794,
    jump_state_795,
    jump_state_796,
    jump_state_797,
    jump_state_798,
    jump_state_799,
    jump_state_800,
    jump_state_801,
    jump_state_802,
    jump_state_803,
    jump_state_804,
    jump_state_805,
    jump_state_806,
    jump_state_807,
    jump_state_808,
    jump_state_809,
    jump_state_810,
    jump_state_811,
    jump_state_812,
    jump_state_813,
    jump_state_814,
    jump_state_815,
    jump_state_816,
    jump_state_817,
    jump_state_818,
    jump_state_819,
    jump_state_820,
    jump_state_821,
    jump_state_822,
    jump_state_823,
    jump_state_824,
    jump_state_825,
    jump_state_826,
    jump_state_827,
    jump_state_828,
    jump_state_829,
    jump_state_830,
    jump_state_831,
    jump_state_832,
    jump_state_833,
    jump_state_834,
    jump_state_835,
    jump_state_836,
    jump_state_837,
    jump_state_838,
    jump_state_839,
    jump_state_840,
    jump_state_841,
    jump_state_842,
    jump_state_843,
    jump_state_844,
    jump_state_845,
    jump_state_846,
    jump_state_847,
    jump_state_848,
    jump_state_849,
    jump_state_850,
    jump_state_851,
    jump_state_852,
    jump_state_853,
    jump_state_854,
    jump_state_855,
    jump_state_856,
    jump_state_857,
    jump_state_858,
    jump_state_859,
    jump_state_860,
    jump_state_861,
    jump_state_862,
    jump_state_863,
    jump_state_864,
    jump_state_865,
    jump_state_866,
    jump_state_867,
    jump_state_868,
    jump_state_869,
    jump_state_870,
    jump_state_871,
    jump_state_872,
    jump_state_873,
    jump_state_874,
    jump_state_875,
    jump_state_876,
    jump_state_877,
    jump_state_878,
    jump_state_879,
    jump_state_880,
    jump_state_881,
    jump_state_882,
    jump_state_883,
    jump_state_884,
    jump_state_885,
    jump_state_886,
    jump_state_887,
    jump_state_888,
    jump_state_889,
    jump_state_890,
    jump_state_891,
    jump_state_892,
    jump_state_893,
    jump_state_894,
    jump_state_895,
    jump_state_896,
    jump_state_897,
    jump_state_898,
    jump_state_899,
    jump_state_900,
    jump_state_901,
    jump_state_902,
    jump_state_903,
    jump_state_904,
    jump_state_905,
    jump_state_906,
    jump_state_907,
    jump_state_908,
    jump_state_909,
    jump_state_910,
    jump_state_911,
    jump_state_912,
    jump_state_913,
    jump_state_914,
    jump_state_915,
    jump_state_916,
    jump_state_917,
    jump_state_918,
    jump_state_919,
    jump_state_920,
    jump_state_921,
    jump_state_922,
    jump_state_923,
    jump_state_924,
    jump_state_925,
    jump_state_926,
    jump_state_927,
    jump_state_928,
    jump_state_929,
    jump_state_930,
    jump_state_931,
    jump_state_932,
    jump_state_933,
    jump_state_934,
    jump_state_935,
    jump_state_936,
    jump_state_937,
    jump_state_938,
    jump_state_939,
    jump_state_940,
    jump_state_941,
    jump_state_942,
    jump_state_943,
    jump_state_944,
    jump_state_945,
    jump_state_946,
    jump_state_947,
    jump_state_948,
    jump_state_949,
    jump_state_950,
    jump_state_951,
    jump_state_952,
    jump_state_953,
    jump_state_954,
    jump_state_955,
    jump_state_956,
    jump_state_957,
    jump_state_958,
    jump_state_959,
    jump_state_960,
    jump_state_961,
    jump_state_962,
    jump_state_963,
    jump_state_964,
    jump_state_965,
    jump_state_966,
    jump_state_967,
    jump_state_968,
    jump_state_969,
    jump_state_970,
    jump_state_971,
    jump_state_972,
    jump_state_973,
    jump_state_974,
    jump_state_975,
    jump_state_976,
    jump_state_977,
    jump_state_978,
    jump_state_979,
    jump_state_980,
    jump_state_981,
    jump_state_982,
    jump_state_983,
    jump_state_984,
    jump_state_985,
    jump_state_986,
    jump_state_987,
    jump_state_988,
    jump_state_989,
    jump_state_990,
    jump_state_991,
    jump_state_992,
    jump_state_993,
    jump_state_994,
    jump_state_995,
    jump_state_996,
    jump_state_997,
    jump_state_998,
    jump_state_999,
    jump_state_1000,
    jump_state_1001,
    jump_state_1002,
    jump_state_1003,
    jump_state_1004,
    jump_state_1005,
    jump_state_1006,
    jump_state_1007,
    jump_state_1008,
    jump_state_1009,
    jump_state_1010,
    jump_state_1011,
    jump_state_1012,
    jump_state_1013,
    jump_state_1014,
    jump_state_1015,
    jump_state_1016,
    jump_state_1017,
    jump_state_1018,
    jump_state_1019,
    jump_state_1020,
    jump_state_1021,
    jump_state_1022,
    jump_state_1023,
    jump_state_1024,
    jump_state_1025,
    jump_state_1026,
    jump_state_1027,
    jump_state_1028,
    jump_state_1029,
    jump_state_1030,
    jump_state_1031,
    jump_state_1032,
    jump_state_1033,
    jump_state_1034,
    jump_state_1035,
    jump_state_1036,
    jump_state_1037,
    jump_state_1038,
    jump_state_1039,
    jump_state_1040,
    jump_state_1041,
    jump_state_1042,
    jump_state_1043,
    jump_state_1044,
    jump_state_1045,
    jump_state_1046,
    jump_state_1047,
    jump_state_1048,
    jump_state_1049,
    jump_state_1050,
    jump_state_1051,
    jump_state_1052,
    jump_state_1053,
    jump_state_1054,
    jump_state_1055,
    jump_state_1056,
    jump_state_1057,
    jump_state_1058,
    jump_state_1059,
    jump_state_1060,
    jump_state_1061,
    jump_state_1062,
    jump_state_1063,
    jump_state_1064,
    jump_state_1065,
    jump_state_1066,
    jump_state_1067,
    jump_state_1068,
    jump_state_1069,
    jump_state_1070,
    jump_state_1071,
    jump_state_1072,
    jump_state_1073,
    jump_state_1074,
    jump_state_1075,
    jump_state_1076,
    jump_state_1077,
    jump_state_1078,
    jump_state_1079,
    jump_state_1080,
    jump_state_1081,
    jump_state_1082,
    jump_state_1083,
    jump_state_1084,
    jump_state_1085,
    jump_state_1086,
    jump_state_1087,
    jump_state_1088,
    jump_state_1089,
    jump_state_1090,
    jump_state_1091,
    jump_state_1092,
    jump_state_1093,
    jump_state_1094,
    jump_state_1095,
    jump_state_1096,
    jump_state_1097,
    jump_state_1098,
    jump_state_1099,
    jump_state_1100,
    jump_state_1101,
    jump_state_1102,
    jump_state_1103,
    jump_state_1104,
    jump_state_1105,
    jump_state_1106,
    jump_state_1107,
    jump_state_1108,
    jump_state_1109,
    jump_state_1110,
    jump_state_1111,
    jump_state_1112,
    jump_state_1113,
    jump_state_1114,
    jump_state_1115,
    jump_state_1116,
    jump_state_1117,
    jump_state_1118,
    jump_state_1119,
    jump_state_1120,
    jump_state_1121,
    jump_state_1122,
    jump_state_1123,
    jump_state_1124,
    jump_state_1125,
    jump_state_1126,
    jump_state_1127,
    jump_state_1128,
    jump_state_1129,
    jump_state_1130,
    jump_state_1131,
    jump_state_1132,
    jump_state_1133,
    jump_state_1134,
    jump_state_1135,
    jump_state_1136,
    jump_state_1137,
    jump_state_1138,
    jump_state_1139,
    jump_state_1140,
    jump_state_1141,
    jump_state_1142,
    jump_state_1143,
    jump_state_1144,
    jump_state_1145,
    jump_state_1146,
    jump_state_1147,
    jump_state_1148,
    jump_state_1149,
    jump_state_1150,
    jump_state_1151,
    jump_state_1152,
    jump_state_1153,
    jump_state_1154,
    jump_state_1155,
    jump_state_1156,
    jump_state_1157,
    jump_state_1158,
    jump_state_1159,
    jump_state_1160,
    jump_state_1161,
    jump_state_1162,
    jump_state_1163,
    jump_state_1164,
    jump_state_1165,
    jump_state_1166,
    jump_state_1167,
    jump_state_1168,
    jump_state_1169,
    jump_state_1170,
    jump_state_1171,
    jump_state_1172,
    jump_state_1173,
    jump_state_1174,
    jump_state_1175,
    jump_state_1176,
    jump_state_1177,
    jump_state_1178,
    jump_state_1179,
    jump_state_1180,
    jump_state_1181,
    jump_state_1182,
    jump_state_1183,
    jump_state_1184,
    jump_state_1185,
    jump_state_1186,
    jump_state_1187,
    jump_state_1188,
    jump_state_1189,
    jump_state_1190,
    jump_state_1191,
    jump_state_1192,
    jump_state_1193,
    jump_state_1194,
    jump_state_1195,
    jump_state_1196,
    jump_state_1197,
    jump_state_1198,
    jump_state_1199,
];

pub const GOTO_STATE_COUNT: usize = 1200;
