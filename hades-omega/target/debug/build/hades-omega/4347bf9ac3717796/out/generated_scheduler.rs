// AUTO-GENERATED GOTO MACHINE — 1200 estados porque 1199 seria insuficiente

// dispatch_goto_state — gerado pelo CHR

#[allow(unused_variables, unused_mut, clippy::never_loop)]
pub fn dispatch_goto_state(ctx: &mut SchedulerContext, state: u32) -> u32 {
    match state % 1200 {
        0 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(0);
            ctx.phase = (ctx.phase + 0) & 0xFF;
            return 606;
        }
        1 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 1 as u8;
            return 125;
        }
        2 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[2 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 844;
        }
        3 => {
            ctx.residual = ctx.residual * 0.999 + 3 as f64 * 0.001;
            return 363;
        }
        4 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(28 as i64);
            return 1082;
        }
        5 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(6);
            return 601;
        }
        6 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 6));
            return 120;
        }
        7 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(7);
            ctx.phase = (ctx.phase + 21) & 0xFF;
            return 839;
        }
        8 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 8 as u8;
            return 358;
        }
        9 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[9 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1077;
        }
        10 => {
            ctx.residual = ctx.residual * 0.999 + 10 as f64 * 0.001;
            return 596;
        }
        11 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(77 as i64);
            return 115;
        }
        12 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(13);
            return 834;
        }
        13 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 13));
            return 353;
        }
        14 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(14);
            ctx.phase = (ctx.phase + 42) & 0xFF;
            return 1072;
        }
        15 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 15 as u8;
            return 591;
        }
        16 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[16 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 110;
        }
        17 => {
            ctx.residual = ctx.residual * 0.999 + 17 as f64 * 0.001;
            return 829;
        }
        18 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(126 as i64);
            return 348;
        }
        19 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(20);
            return 1067;
        }
        20 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 20));
            return 586;
        }
        21 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(21);
            ctx.phase = (ctx.phase + 63) & 0xFF;
            return 105;
        }
        22 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 22 as u8;
            return 824;
        }
        23 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[23 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 343;
        }
        24 => {
            ctx.residual = ctx.residual * 0.999 + 24 as f64 * 0.001;
            return 1062;
        }
        25 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(175 as i64);
            return 581;
        }
        26 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(27);
            return 100;
        }
        27 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 27));
            return 819;
        }
        28 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(28);
            ctx.phase = (ctx.phase + 84) & 0xFF;
            return 338;
        }
        29 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 29 as u8;
            return 1057;
        }
        30 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[30 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 576;
        }
        31 => {
            ctx.residual = ctx.residual * 0.999 + 31 as f64 * 0.001;
            return 95;
        }
        32 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(224 as i64);
            return 814;
        }
        33 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(34);
            return 333;
        }
        34 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 34));
            return 1052;
        }
        35 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(35);
            ctx.phase = (ctx.phase + 105) & 0xFF;
            return 571;
        }
        36 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 36 as u8;
            return 90;
        }
        37 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[37 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 809;
        }
        38 => {
            ctx.residual = ctx.residual * 0.999 + 38 as f64 * 0.001;
            return 328;
        }
        39 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(273 as i64);
            return 1047;
        }
        40 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(41);
            return 566;
        }
        41 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 41));
            return 85;
        }
        42 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(42);
            ctx.phase = (ctx.phase + 126) & 0xFF;
            return 804;
        }
        43 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 43 as u8;
            return 323;
        }
        44 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[44 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1042;
        }
        45 => {
            ctx.residual = ctx.residual * 0.999 + 45 as f64 * 0.001;
            return 561;
        }
        46 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(322 as i64);
            return 80;
        }
        47 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(48);
            return 799;
        }
        48 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 48));
            return 318;
        }
        49 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(49);
            ctx.phase = (ctx.phase + 19) & 0xFF;
            return 1037;
        }
        50 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 50 as u8;
            return 556;
        }
        51 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[51 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 75;
        }
        52 => {
            ctx.residual = ctx.residual * 0.999 + 52 as f64 * 0.001;
            return 794;
        }
        53 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(371 as i64);
            return 313;
        }
        54 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(55);
            return 1032;
        }
        55 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 55));
            return 551;
        }
        56 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(56);
            ctx.phase = (ctx.phase + 40) & 0xFF;
            return 70;
        }
        57 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 57 as u8;
            return 789;
        }
        58 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[58 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 308;
        }
        59 => {
            ctx.residual = ctx.residual * 0.999 + 59 as f64 * 0.001;
            return 1027;
        }
        60 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(420 as i64);
            return 546;
        }
        61 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(62);
            return 65;
        }
        62 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 62));
            return 784;
        }
        63 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(63);
            ctx.phase = (ctx.phase + 61) & 0xFF;
            return 303;
        }
        64 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 64 as u8;
            return 1022;
        }
        65 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[65 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 541;
        }
        66 => {
            ctx.residual = ctx.residual * 0.999 + 66 as f64 * 0.001;
            return 60;
        }
        67 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(469 as i64);
            return 779;
        }
        68 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(69);
            return 298;
        }
        69 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 69));
            return 1017;
        }
        70 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(70);
            ctx.phase = (ctx.phase + 82) & 0xFF;
            return 536;
        }
        71 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 71 as u8;
            return 55;
        }
        72 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[72 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 774;
        }
        73 => {
            ctx.residual = ctx.residual * 0.999 + 73 as f64 * 0.001;
            return 293;
        }
        74 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(518 as i64);
            return 1012;
        }
        75 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(76);
            return 531;
        }
        76 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 76));
            return 50;
        }
        77 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(77);
            ctx.phase = (ctx.phase + 103) & 0xFF;
            return 769;
        }
        78 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 78 as u8;
            return 288;
        }
        79 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[79 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1007;
        }
        80 => {
            ctx.residual = ctx.residual * 0.999 + 80 as f64 * 0.001;
            return 526;
        }
        81 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(567 as i64);
            return 45;
        }
        82 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(83);
            return 764;
        }
        83 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 83));
            return 283;
        }
        84 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(84);
            ctx.phase = (ctx.phase + 124) & 0xFF;
            return 1002;
        }
        85 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 85 as u8;
            return 521;
        }
        86 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[86 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 40;
        }
        87 => {
            ctx.residual = ctx.residual * 0.999 + 87 as f64 * 0.001;
            return 759;
        }
        88 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(616 as i64);
            return 278;
        }
        89 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(90);
            return 997;
        }
        90 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 90));
            return 516;
        }
        91 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(91);
            ctx.phase = (ctx.phase + 17) & 0xFF;
            return 35;
        }
        92 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 92 as u8;
            return 754;
        }
        93 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[93 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 273;
        }
        94 => {
            ctx.residual = ctx.residual * 0.999 + 94 as f64 * 0.001;
            return 992;
        }
        95 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(665 as i64);
            return 511;
        }
        96 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(97);
            return 30;
        }
        97 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 97));
            return 749;
        }
        98 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(98);
            ctx.phase = (ctx.phase + 38) & 0xFF;
            return 268;
        }
        99 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 99 as u8;
            return 987;
        }
        100 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[100 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 506;
        }
        101 => {
            ctx.residual = ctx.residual * 0.999 + 1 as f64 * 0.001;
            return 25;
        }
        102 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(714 as i64);
            return 744;
        }
        103 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(104);
            return 263;
        }
        104 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 104));
            return 982;
        }
        105 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(105);
            ctx.phase = (ctx.phase + 59) & 0xFF;
            return 501;
        }
        106 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 106 as u8;
            return 20;
        }
        107 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[107 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 739;
        }
        108 => {
            ctx.residual = ctx.residual * 0.999 + 8 as f64 * 0.001;
            return 258;
        }
        109 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(763 as i64);
            return 977;
        }
        110 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(111);
            return 496;
        }
        111 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 111));
            return 15;
        }
        112 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(112);
            ctx.phase = (ctx.phase + 80) & 0xFF;
            return 734;
        }
        113 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 113 as u8;
            return 253;
        }
        114 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[114 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 972;
        }
        115 => {
            ctx.residual = ctx.residual * 0.999 + 15 as f64 * 0.001;
            return 491;
        }
        116 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(812 as i64);
            return 10;
        }
        117 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(118);
            return 729;
        }
        118 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 118));
            return 248;
        }
        119 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(119);
            ctx.phase = (ctx.phase + 101) & 0xFF;
            return 967;
        }
        120 => {
            ctx.entropy = ctx.entropy.rotate_left(28);
            ctx.phase ^= 120 as u8;
            return 486;
        }
        121 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[121 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 5;
        }
        122 => {
            ctx.residual = ctx.residual * 0.999 + 22 as f64 * 0.001;
            return 724;
        }
        123 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(861 as i64);
            return 243;
        }
        124 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(125);
            return 962;
        }
        125 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 125));
            return 481;
        }
        126 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(126);
            ctx.phase = (ctx.phase + 122) & 0xFF;
            return 0;
        }
        127 => {
            ctx.entropy = ctx.entropy.rotate_left(4);
            ctx.phase ^= 127 as u8;
            return 719;
        }
        128 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[128 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 238;
        }
        129 => {
            ctx.residual = ctx.residual * 0.999 + 29 as f64 * 0.001;
            return 957;
        }
        130 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(910 as i64);
            return 476;
        }
        131 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(132);
            return 1195;
        }
        132 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 132));
            return 714;
        }
        133 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(133);
            ctx.phase = (ctx.phase + 15) & 0xFF;
            return 233;
        }
        134 => {
            ctx.entropy = ctx.entropy.rotate_left(11);
            ctx.phase ^= 134 as u8;
            return 952;
        }
        135 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[135 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 471;
        }
        136 => {
            ctx.residual = ctx.residual * 0.999 + 36 as f64 * 0.001;
            return 1190;
        }
        137 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(959 as i64);
            return 709;
        }
        138 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(139);
            return 228;
        }
        139 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 139));
            return 947;
        }
        140 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(140);
            ctx.phase = (ctx.phase + 36) & 0xFF;
            return 466;
        }
        141 => {
            ctx.entropy = ctx.entropy.rotate_left(18);
            ctx.phase ^= 141 as u8;
            return 1185;
        }
        142 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[142 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 704;
        }
        143 => {
            ctx.residual = ctx.residual * 0.999 + 43 as f64 * 0.001;
            return 223;
        }
        144 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1008 as i64);
            return 942;
        }
        145 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(146);
            return 461;
        }
        146 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 146));
            return 1180;
        }
        147 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(147);
            ctx.phase = (ctx.phase + 57) & 0xFF;
            return 699;
        }
        148 => {
            ctx.entropy = ctx.entropy.rotate_left(25);
            ctx.phase ^= 148 as u8;
            return 218;
        }
        149 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[149 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 937;
        }
        150 => {
            ctx.residual = ctx.residual * 0.999 + 50 as f64 * 0.001;
            return 456;
        }
        151 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1057 as i64);
            return 1175;
        }
        152 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(153);
            return 694;
        }
        153 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 153));
            return 213;
        }
        154 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(154);
            ctx.phase = (ctx.phase + 78) & 0xFF;
            return 932;
        }
        155 => {
            ctx.entropy = ctx.entropy.rotate_left(1);
            ctx.phase ^= 155 as u8;
            return 451;
        }
        156 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[156 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1170;
        }
        157 => {
            ctx.residual = ctx.residual * 0.999 + 57 as f64 * 0.001;
            return 689;
        }
        158 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1106 as i64);
            return 208;
        }
        159 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(160);
            return 927;
        }
        160 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 160));
            return 446;
        }
        161 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(161);
            ctx.phase = (ctx.phase + 99) & 0xFF;
            return 1165;
        }
        162 => {
            ctx.entropy = ctx.entropy.rotate_left(8);
            ctx.phase ^= 162 as u8;
            return 684;
        }
        163 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[163 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 203;
        }
        164 => {
            ctx.residual = ctx.residual * 0.999 + 64 as f64 * 0.001;
            return 922;
        }
        165 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1155 as i64);
            return 441;
        }
        166 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(167);
            return 1160;
        }
        167 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 167));
            return 679;
        }
        168 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(168);
            ctx.phase = (ctx.phase + 120) & 0xFF;
            return 198;
        }
        169 => {
            ctx.entropy = ctx.entropy.rotate_left(15);
            ctx.phase ^= 169 as u8;
            return 917;
        }
        170 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[170 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 436;
        }
        171 => {
            ctx.residual = ctx.residual * 0.999 + 71 as f64 * 0.001;
            return 1155;
        }
        172 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1204 as i64);
            return 674;
        }
        173 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(174);
            return 193;
        }
        174 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 174));
            return 912;
        }
        175 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(175);
            ctx.phase = (ctx.phase + 13) & 0xFF;
            return 431;
        }
        176 => {
            ctx.entropy = ctx.entropy.rotate_left(22);
            ctx.phase ^= 176 as u8;
            return 1150;
        }
        177 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[177 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 669;
        }
        178 => {
            ctx.residual = ctx.residual * 0.999 + 78 as f64 * 0.001;
            return 188;
        }
        179 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1253 as i64);
            return 907;
        }
        180 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(181);
            return 426;
        }
        181 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 181));
            return 1145;
        }
        182 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(182);
            ctx.phase = (ctx.phase + 34) & 0xFF;
            return 664;
        }
        183 => {
            ctx.entropy = ctx.entropy.rotate_left(29);
            ctx.phase ^= 183 as u8;
            return 183;
        }
        184 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[184 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 902;
        }
        185 => {
            ctx.residual = ctx.residual * 0.999 + 85 as f64 * 0.001;
            return 421;
        }
        186 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1302 as i64);
            return 1140;
        }
        187 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(188);
            return 659;
        }
        188 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 188));
            return 178;
        }
        189 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(189);
            ctx.phase = (ctx.phase + 55) & 0xFF;
            return 897;
        }
        190 => {
            ctx.entropy = ctx.entropy.rotate_left(5);
            ctx.phase ^= 190 as u8;
            return 416;
        }
        191 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[191 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1135;
        }
        192 => {
            ctx.residual = ctx.residual * 0.999 + 92 as f64 * 0.001;
            return 654;
        }
        193 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1351 as i64);
            return 173;
        }
        194 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(195);
            return 892;
        }
        195 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 195));
            return 411;
        }
        196 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(196);
            ctx.phase = (ctx.phase + 76) & 0xFF;
            return 1130;
        }
        197 => {
            ctx.entropy = ctx.entropy.rotate_left(12);
            ctx.phase ^= 197 as u8;
            return 649;
        }
        198 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[198 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 168;
        }
        199 => {
            ctx.residual = ctx.residual * 0.999 + 99 as f64 * 0.001;
            return 887;
        }
        200 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1400 as i64);
            return 406;
        }
        201 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(202);
            return 1125;
        }
        202 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 202));
            return 644;
        }
        203 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(203);
            ctx.phase = (ctx.phase + 97) & 0xFF;
            return 163;
        }
        204 => {
            ctx.entropy = ctx.entropy.rotate_left(19);
            ctx.phase ^= 204 as u8;
            return 882;
        }
        205 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[205 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 401;
        }
        206 => {
            ctx.residual = ctx.residual * 0.999 + 6 as f64 * 0.001;
            return 1120;
        }
        207 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1449 as i64);
            return 639;
        }
        208 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(209);
            return 158;
        }
        209 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 209));
            return 877;
        }
        210 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(210);
            ctx.phase = (ctx.phase + 118) & 0xFF;
            return 396;
        }
        211 => {
            ctx.entropy = ctx.entropy.rotate_left(26);
            ctx.phase ^= 211 as u8;
            return 1115;
        }
        212 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[212 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 634;
        }
        213 => {
            ctx.residual = ctx.residual * 0.999 + 13 as f64 * 0.001;
            return 153;
        }
        214 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1498 as i64);
            return 872;
        }
        215 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(216);
            return 391;
        }
        216 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 216));
            return 1110;
        }
        217 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(217);
            ctx.phase = (ctx.phase + 11) & 0xFF;
            return 629;
        }
        218 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 218 as u8;
            return 148;
        }
        219 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[219 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 867;
        }
        220 => {
            ctx.residual = ctx.residual * 0.999 + 20 as f64 * 0.001;
            return 386;
        }
        221 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1547 as i64);
            return 1105;
        }
        222 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(223);
            return 624;
        }
        223 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 223));
            return 143;
        }
        224 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(224);
            ctx.phase = (ctx.phase + 32) & 0xFF;
            return 862;
        }
        225 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 225 as u8;
            return 381;
        }
        226 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[226 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1100;
        }
        227 => {
            ctx.residual = ctx.residual * 0.999 + 27 as f64 * 0.001;
            return 619;
        }
        228 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1596 as i64);
            return 138;
        }
        229 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(230);
            return 857;
        }
        230 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 230));
            return 376;
        }
        231 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(231);
            ctx.phase = (ctx.phase + 53) & 0xFF;
            return 1095;
        }
        232 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 232 as u8;
            return 614;
        }
        233 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[233 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 133;
        }
        234 => {
            ctx.residual = ctx.residual * 0.999 + 34 as f64 * 0.001;
            return 852;
        }
        235 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1645 as i64);
            return 371;
        }
        236 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(237);
            return 1090;
        }
        237 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 237));
            return 609;
        }
        238 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(238);
            ctx.phase = (ctx.phase + 74) & 0xFF;
            return 128;
        }
        239 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 239 as u8;
            return 847;
        }
        240 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[240 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 366;
        }
        241 => {
            ctx.residual = ctx.residual * 0.999 + 41 as f64 * 0.001;
            return 1085;
        }
        242 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1694 as i64);
            return 604;
        }
        243 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(244);
            return 123;
        }
        244 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 244));
            return 842;
        }
        245 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(245);
            ctx.phase = (ctx.phase + 95) & 0xFF;
            return 361;
        }
        246 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 246 as u8;
            return 1080;
        }
        247 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[247 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 599;
        }
        248 => {
            ctx.residual = ctx.residual * 0.999 + 48 as f64 * 0.001;
            return 118;
        }
        249 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1743 as i64);
            return 837;
        }
        250 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(251);
            return 356;
        }
        251 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 251));
            return 1075;
        }
        252 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(252);
            ctx.phase = (ctx.phase + 116) & 0xFF;
            return 594;
        }
        253 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 253 as u8;
            return 113;
        }
        254 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[254 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 832;
        }
        255 => {
            ctx.residual = ctx.residual * 0.999 + 55 as f64 * 0.001;
            return 351;
        }
        256 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1792 as i64);
            return 1070;
        }
        257 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(258);
            return 589;
        }
        258 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 258));
            return 108;
        }
        259 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(3);
            ctx.phase = (ctx.phase + 9) & 0xFF;
            return 827;
        }
        260 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 4 as u8;
            return 346;
        }
        261 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[261 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1065;
        }
        262 => {
            ctx.residual = ctx.residual * 0.999 + 62 as f64 * 0.001;
            return 584;
        }
        263 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1841 as i64);
            return 103;
        }
        264 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(265);
            return 822;
        }
        265 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 265));
            return 341;
        }
        266 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(10);
            ctx.phase = (ctx.phase + 30) & 0xFF;
            return 1060;
        }
        267 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 11 as u8;
            return 579;
        }
        268 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[268 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 98;
        }
        269 => {
            ctx.residual = ctx.residual * 0.999 + 69 as f64 * 0.001;
            return 817;
        }
        270 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1890 as i64);
            return 336;
        }
        271 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(272);
            return 1055;
        }
        272 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 272));
            return 574;
        }
        273 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(17);
            ctx.phase = (ctx.phase + 51) & 0xFF;
            return 93;
        }
        274 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 18 as u8;
            return 812;
        }
        275 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[275 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 331;
        }
        276 => {
            ctx.residual = ctx.residual * 0.999 + 76 as f64 * 0.001;
            return 1050;
        }
        277 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1939 as i64);
            return 569;
        }
        278 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(279);
            return 88;
        }
        279 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 279));
            return 807;
        }
        280 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(24);
            ctx.phase = (ctx.phase + 72) & 0xFF;
            return 326;
        }
        281 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 25 as u8;
            return 1045;
        }
        282 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[282 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 564;
        }
        283 => {
            ctx.residual = ctx.residual * 0.999 + 83 as f64 * 0.001;
            return 83;
        }
        284 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(1988 as i64);
            return 802;
        }
        285 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(286);
            return 321;
        }
        286 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 286));
            return 1040;
        }
        287 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(31);
            ctx.phase = (ctx.phase + 93) & 0xFF;
            return 559;
        }
        288 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 32 as u8;
            return 78;
        }
        289 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[289 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 797;
        }
        290 => {
            ctx.residual = ctx.residual * 0.999 + 90 as f64 * 0.001;
            return 316;
        }
        291 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2037 as i64);
            return 1035;
        }
        292 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(293);
            return 554;
        }
        293 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 293));
            return 73;
        }
        294 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(38);
            ctx.phase = (ctx.phase + 114) & 0xFF;
            return 792;
        }
        295 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 39 as u8;
            return 311;
        }
        296 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[296 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1030;
        }
        297 => {
            ctx.residual = ctx.residual * 0.999 + 97 as f64 * 0.001;
            return 549;
        }
        298 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2086 as i64);
            return 68;
        }
        299 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(300);
            return 787;
        }
        300 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 300));
            return 306;
        }
        301 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(45);
            ctx.phase = (ctx.phase + 7) & 0xFF;
            return 1025;
        }
        302 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 46 as u8;
            return 544;
        }
        303 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[303 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 63;
        }
        304 => {
            ctx.residual = ctx.residual * 0.999 + 4 as f64 * 0.001;
            return 782;
        }
        305 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2135 as i64);
            return 301;
        }
        306 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(307);
            return 1020;
        }
        307 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 307));
            return 539;
        }
        308 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(52);
            ctx.phase = (ctx.phase + 28) & 0xFF;
            return 58;
        }
        309 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 53 as u8;
            return 777;
        }
        310 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[310 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 296;
        }
        311 => {
            ctx.residual = ctx.residual * 0.999 + 11 as f64 * 0.001;
            return 1015;
        }
        312 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2184 as i64);
            return 534;
        }
        313 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(314);
            return 53;
        }
        314 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 314));
            return 772;
        }
        315 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(59);
            ctx.phase = (ctx.phase + 49) & 0xFF;
            return 291;
        }
        316 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 60 as u8;
            return 1010;
        }
        317 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[317 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 529;
        }
        318 => {
            ctx.residual = ctx.residual * 0.999 + 18 as f64 * 0.001;
            return 48;
        }
        319 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2233 as i64);
            return 767;
        }
        320 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(321);
            return 286;
        }
        321 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 321));
            return 1005;
        }
        322 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(66);
            ctx.phase = (ctx.phase + 70) & 0xFF;
            return 524;
        }
        323 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 67 as u8;
            return 43;
        }
        324 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[324 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 762;
        }
        325 => {
            ctx.residual = ctx.residual * 0.999 + 25 as f64 * 0.001;
            return 281;
        }
        326 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2282 as i64);
            return 1000;
        }
        327 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(328);
            return 519;
        }
        328 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 328));
            return 38;
        }
        329 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(73);
            ctx.phase = (ctx.phase + 91) & 0xFF;
            return 757;
        }
        330 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 74 as u8;
            return 276;
        }
        331 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[331 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 995;
        }
        332 => {
            ctx.residual = ctx.residual * 0.999 + 32 as f64 * 0.001;
            return 514;
        }
        333 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2331 as i64);
            return 33;
        }
        334 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(335);
            return 752;
        }
        335 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 335));
            return 271;
        }
        336 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(80);
            ctx.phase = (ctx.phase + 112) & 0xFF;
            return 990;
        }
        337 => {
            ctx.entropy = ctx.entropy.rotate_left(28);
            ctx.phase ^= 81 as u8;
            return 509;
        }
        338 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[338 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 28;
        }
        339 => {
            ctx.residual = ctx.residual * 0.999 + 39 as f64 * 0.001;
            return 747;
        }
        340 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2380 as i64);
            return 266;
        }
        341 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(342);
            return 985;
        }
        342 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 342));
            return 504;
        }
        343 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(87);
            ctx.phase = (ctx.phase + 5) & 0xFF;
            return 23;
        }
        344 => {
            ctx.entropy = ctx.entropy.rotate_left(4);
            ctx.phase ^= 88 as u8;
            return 742;
        }
        345 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[345 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 261;
        }
        346 => {
            ctx.residual = ctx.residual * 0.999 + 46 as f64 * 0.001;
            return 980;
        }
        347 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2429 as i64);
            return 499;
        }
        348 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(349);
            return 18;
        }
        349 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 349));
            return 737;
        }
        350 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(94);
            ctx.phase = (ctx.phase + 26) & 0xFF;
            return 256;
        }
        351 => {
            ctx.entropy = ctx.entropy.rotate_left(11);
            ctx.phase ^= 95 as u8;
            return 975;
        }
        352 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[352 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 494;
        }
        353 => {
            ctx.residual = ctx.residual * 0.999 + 53 as f64 * 0.001;
            return 13;
        }
        354 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2478 as i64);
            return 732;
        }
        355 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(356);
            return 251;
        }
        356 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 356));
            return 970;
        }
        357 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(101);
            ctx.phase = (ctx.phase + 47) & 0xFF;
            return 489;
        }
        358 => {
            ctx.entropy = ctx.entropy.rotate_left(18);
            ctx.phase ^= 102 as u8;
            return 8;
        }
        359 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[359 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 727;
        }
        360 => {
            ctx.residual = ctx.residual * 0.999 + 60 as f64 * 0.001;
            return 246;
        }
        361 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2527 as i64);
            return 965;
        }
        362 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(363);
            return 484;
        }
        363 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 363));
            return 3;
        }
        364 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(108);
            ctx.phase = (ctx.phase + 68) & 0xFF;
            return 722;
        }
        365 => {
            ctx.entropy = ctx.entropy.rotate_left(25);
            ctx.phase ^= 109 as u8;
            return 241;
        }
        366 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[366 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 960;
        }
        367 => {
            ctx.residual = ctx.residual * 0.999 + 67 as f64 * 0.001;
            return 479;
        }
        368 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2576 as i64);
            return 1198;
        }
        369 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(370);
            return 717;
        }
        370 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 370));
            return 236;
        }
        371 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(115);
            ctx.phase = (ctx.phase + 89) & 0xFF;
            return 955;
        }
        372 => {
            ctx.entropy = ctx.entropy.rotate_left(1);
            ctx.phase ^= 116 as u8;
            return 474;
        }
        373 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[373 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1193;
        }
        374 => {
            ctx.residual = ctx.residual * 0.999 + 74 as f64 * 0.001;
            return 712;
        }
        375 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2625 as i64);
            return 231;
        }
        376 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(377);
            return 950;
        }
        377 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 377));
            return 469;
        }
        378 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(122);
            ctx.phase = (ctx.phase + 110) & 0xFF;
            return 1188;
        }
        379 => {
            ctx.entropy = ctx.entropy.rotate_left(8);
            ctx.phase ^= 123 as u8;
            return 707;
        }
        380 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[380 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 226;
        }
        381 => {
            ctx.residual = ctx.residual * 0.999 + 81 as f64 * 0.001;
            return 945;
        }
        382 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2674 as i64);
            return 464;
        }
        383 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(384);
            return 1183;
        }
        384 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 384));
            return 702;
        }
        385 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(129);
            ctx.phase = (ctx.phase + 3) & 0xFF;
            return 221;
        }
        386 => {
            ctx.entropy = ctx.entropy.rotate_left(15);
            ctx.phase ^= 130 as u8;
            return 940;
        }
        387 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[387 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 459;
        }
        388 => {
            ctx.residual = ctx.residual * 0.999 + 88 as f64 * 0.001;
            return 1178;
        }
        389 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2723 as i64);
            return 697;
        }
        390 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(391);
            return 216;
        }
        391 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 391));
            return 935;
        }
        392 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(136);
            ctx.phase = (ctx.phase + 24) & 0xFF;
            return 454;
        }
        393 => {
            ctx.entropy = ctx.entropy.rotate_left(22);
            ctx.phase ^= 137 as u8;
            return 1173;
        }
        394 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[394 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 692;
        }
        395 => {
            ctx.residual = ctx.residual * 0.999 + 95 as f64 * 0.001;
            return 211;
        }
        396 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2772 as i64);
            return 930;
        }
        397 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(398);
            return 449;
        }
        398 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 398));
            return 1168;
        }
        399 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(143);
            ctx.phase = (ctx.phase + 45) & 0xFF;
            return 687;
        }
        400 => {
            ctx.entropy = ctx.entropy.rotate_left(29);
            ctx.phase ^= 144 as u8;
            return 206;
        }
        401 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[401 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 925;
        }
        402 => {
            ctx.residual = ctx.residual * 0.999 + 2 as f64 * 0.001;
            return 444;
        }
        403 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2821 as i64);
            return 1163;
        }
        404 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(405);
            return 682;
        }
        405 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 405));
            return 201;
        }
        406 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(150);
            ctx.phase = (ctx.phase + 66) & 0xFF;
            return 920;
        }
        407 => {
            ctx.entropy = ctx.entropy.rotate_left(5);
            ctx.phase ^= 151 as u8;
            return 439;
        }
        408 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[408 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1158;
        }
        409 => {
            ctx.residual = ctx.residual * 0.999 + 9 as f64 * 0.001;
            return 677;
        }
        410 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2870 as i64);
            return 196;
        }
        411 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(412);
            return 915;
        }
        412 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 412));
            return 434;
        }
        413 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(157);
            ctx.phase = (ctx.phase + 87) & 0xFF;
            return 1153;
        }
        414 => {
            ctx.entropy = ctx.entropy.rotate_left(12);
            ctx.phase ^= 158 as u8;
            return 672;
        }
        415 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[415 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 191;
        }
        416 => {
            ctx.residual = ctx.residual * 0.999 + 16 as f64 * 0.001;
            return 910;
        }
        417 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2919 as i64);
            return 429;
        }
        418 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(419);
            return 1148;
        }
        419 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 419));
            return 667;
        }
        420 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(164);
            ctx.phase = (ctx.phase + 108) & 0xFF;
            return 186;
        }
        421 => {
            ctx.entropy = ctx.entropy.rotate_left(19);
            ctx.phase ^= 165 as u8;
            return 905;
        }
        422 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[422 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 424;
        }
        423 => {
            ctx.residual = ctx.residual * 0.999 + 23 as f64 * 0.001;
            return 1143;
        }
        424 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(2968 as i64);
            return 662;
        }
        425 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(426);
            return 181;
        }
        426 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 426));
            return 900;
        }
        427 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(171);
            ctx.phase = (ctx.phase + 1) & 0xFF;
            return 419;
        }
        428 => {
            ctx.entropy = ctx.entropy.rotate_left(26);
            ctx.phase ^= 172 as u8;
            return 1138;
        }
        429 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[429 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 657;
        }
        430 => {
            ctx.residual = ctx.residual * 0.999 + 30 as f64 * 0.001;
            return 176;
        }
        431 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3017 as i64);
            return 895;
        }
        432 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(433);
            return 414;
        }
        433 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 433));
            return 1133;
        }
        434 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(178);
            ctx.phase = (ctx.phase + 22) & 0xFF;
            return 652;
        }
        435 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 179 as u8;
            return 171;
        }
        436 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[436 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 890;
        }
        437 => {
            ctx.residual = ctx.residual * 0.999 + 37 as f64 * 0.001;
            return 409;
        }
        438 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3066 as i64);
            return 1128;
        }
        439 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(440);
            return 647;
        }
        440 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 440));
            return 166;
        }
        441 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(185);
            ctx.phase = (ctx.phase + 43) & 0xFF;
            return 885;
        }
        442 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 186 as u8;
            return 404;
        }
        443 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[443 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1123;
        }
        444 => {
            ctx.residual = ctx.residual * 0.999 + 44 as f64 * 0.001;
            return 642;
        }
        445 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3115 as i64);
            return 161;
        }
        446 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(447);
            return 880;
        }
        447 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 447));
            return 399;
        }
        448 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(192);
            ctx.phase = (ctx.phase + 64) & 0xFF;
            return 1118;
        }
        449 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 193 as u8;
            return 637;
        }
        450 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[450 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 156;
        }
        451 => {
            ctx.residual = ctx.residual * 0.999 + 51 as f64 * 0.001;
            return 875;
        }
        452 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3164 as i64);
            return 394;
        }
        453 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(454);
            return 1113;
        }
        454 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 454));
            return 632;
        }
        455 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(199);
            ctx.phase = (ctx.phase + 85) & 0xFF;
            return 151;
        }
        456 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 200 as u8;
            return 870;
        }
        457 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[457 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 389;
        }
        458 => {
            ctx.residual = ctx.residual * 0.999 + 58 as f64 * 0.001;
            return 1108;
        }
        459 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3213 as i64);
            return 627;
        }
        460 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(461);
            return 146;
        }
        461 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 461));
            return 865;
        }
        462 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(206);
            ctx.phase = (ctx.phase + 106) & 0xFF;
            return 384;
        }
        463 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 207 as u8;
            return 1103;
        }
        464 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[464 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 622;
        }
        465 => {
            ctx.residual = ctx.residual * 0.999 + 65 as f64 * 0.001;
            return 141;
        }
        466 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3262 as i64);
            return 860;
        }
        467 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(468);
            return 379;
        }
        468 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 468));
            return 1098;
        }
        469 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(213);
            ctx.phase = (ctx.phase + 127) & 0xFF;
            return 617;
        }
        470 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 214 as u8;
            return 136;
        }
        471 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[471 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 855;
        }
        472 => {
            ctx.residual = ctx.residual * 0.999 + 72 as f64 * 0.001;
            return 374;
        }
        473 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3311 as i64);
            return 1093;
        }
        474 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(475);
            return 612;
        }
        475 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 475));
            return 131;
        }
        476 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(220);
            ctx.phase = (ctx.phase + 20) & 0xFF;
            return 850;
        }
        477 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 221 as u8;
            return 369;
        }
        478 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[478 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1088;
        }
        479 => {
            ctx.residual = ctx.residual * 0.999 + 79 as f64 * 0.001;
            return 607;
        }
        480 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3360 as i64);
            return 126;
        }
        481 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(482);
            return 845;
        }
        482 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 482));
            return 364;
        }
        483 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(227);
            ctx.phase = (ctx.phase + 41) & 0xFF;
            return 1083;
        }
        484 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 228 as u8;
            return 602;
        }
        485 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[485 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 121;
        }
        486 => {
            ctx.residual = ctx.residual * 0.999 + 86 as f64 * 0.001;
            return 840;
        }
        487 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3409 as i64);
            return 359;
        }
        488 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(489);
            return 1078;
        }
        489 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 489));
            return 597;
        }
        490 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(234);
            ctx.phase = (ctx.phase + 62) & 0xFF;
            return 116;
        }
        491 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 235 as u8;
            return 835;
        }
        492 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[492 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 354;
        }
        493 => {
            ctx.residual = ctx.residual * 0.999 + 93 as f64 * 0.001;
            return 1073;
        }
        494 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3458 as i64);
            return 592;
        }
        495 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(496);
            return 111;
        }
        496 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 496));
            return 830;
        }
        497 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(241);
            ctx.phase = (ctx.phase + 83) & 0xFF;
            return 349;
        }
        498 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 242 as u8;
            return 1068;
        }
        499 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[499 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 587;
        }
        500 => {
            ctx.residual = ctx.residual * 0.999 + 0 as f64 * 0.001;
            return 106;
        }
        501 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3507 as i64);
            return 825;
        }
        502 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(503);
            return 344;
        }
        503 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 503));
            return 1063;
        }
        504 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(248);
            ctx.phase = (ctx.phase + 104) & 0xFF;
            return 582;
        }
        505 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 249 as u8;
            return 101;
        }
        506 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[506 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 820;
        }
        507 => {
            ctx.residual = ctx.residual * 0.999 + 7 as f64 * 0.001;
            return 339;
        }
        508 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3556 as i64);
            return 1058;
        }
        509 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(510);
            return 577;
        }
        510 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 510));
            return 96;
        }
        511 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(255);
            ctx.phase = (ctx.phase + 125) & 0xFF;
            return 815;
        }
        512 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 0 as u8;
            return 334;
        }
        513 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[513 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1053;
        }
        514 => {
            ctx.residual = ctx.residual * 0.999 + 14 as f64 * 0.001;
            return 572;
        }
        515 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3605 as i64);
            return 91;
        }
        516 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(517);
            return 810;
        }
        517 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 517));
            return 329;
        }
        518 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(6);
            ctx.phase = (ctx.phase + 18) & 0xFF;
            return 1048;
        }
        519 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 7 as u8;
            return 567;
        }
        520 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[520 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 86;
        }
        521 => {
            ctx.residual = ctx.residual * 0.999 + 21 as f64 * 0.001;
            return 805;
        }
        522 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3654 as i64);
            return 324;
        }
        523 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(524);
            return 1043;
        }
        524 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 524));
            return 562;
        }
        525 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(13);
            ctx.phase = (ctx.phase + 39) & 0xFF;
            return 81;
        }
        526 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 14 as u8;
            return 800;
        }
        527 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[527 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 319;
        }
        528 => {
            ctx.residual = ctx.residual * 0.999 + 28 as f64 * 0.001;
            return 1038;
        }
        529 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3703 as i64);
            return 557;
        }
        530 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(531);
            return 76;
        }
        531 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 531));
            return 795;
        }
        532 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(20);
            ctx.phase = (ctx.phase + 60) & 0xFF;
            return 314;
        }
        533 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 21 as u8;
            return 1033;
        }
        534 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[534 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 552;
        }
        535 => {
            ctx.residual = ctx.residual * 0.999 + 35 as f64 * 0.001;
            return 71;
        }
        536 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3752 as i64);
            return 790;
        }
        537 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(538);
            return 309;
        }
        538 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 538));
            return 1028;
        }
        539 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(27);
            ctx.phase = (ctx.phase + 81) & 0xFF;
            return 547;
        }
        540 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 28 as u8;
            return 66;
        }
        541 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[541 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 785;
        }
        542 => {
            ctx.residual = ctx.residual * 0.999 + 42 as f64 * 0.001;
            return 304;
        }
        543 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3801 as i64);
            return 1023;
        }
        544 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(545);
            return 542;
        }
        545 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 545));
            return 61;
        }
        546 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(34);
            ctx.phase = (ctx.phase + 102) & 0xFF;
            return 780;
        }
        547 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 35 as u8;
            return 299;
        }
        548 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[548 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1018;
        }
        549 => {
            ctx.residual = ctx.residual * 0.999 + 49 as f64 * 0.001;
            return 537;
        }
        550 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3850 as i64);
            return 56;
        }
        551 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(552);
            return 775;
        }
        552 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 552));
            return 294;
        }
        553 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(41);
            ctx.phase = (ctx.phase + 123) & 0xFF;
            return 1013;
        }
        554 => {
            ctx.entropy = ctx.entropy.rotate_left(28);
            ctx.phase ^= 42 as u8;
            return 532;
        }
        555 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[555 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 51;
        }
        556 => {
            ctx.residual = ctx.residual * 0.999 + 56 as f64 * 0.001;
            return 770;
        }
        557 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3899 as i64);
            return 289;
        }
        558 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(559);
            return 1008;
        }
        559 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 559));
            return 527;
        }
        560 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(48);
            ctx.phase = (ctx.phase + 16) & 0xFF;
            return 46;
        }
        561 => {
            ctx.entropy = ctx.entropy.rotate_left(4);
            ctx.phase ^= 49 as u8;
            return 765;
        }
        562 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[562 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 284;
        }
        563 => {
            ctx.residual = ctx.residual * 0.999 + 63 as f64 * 0.001;
            return 1003;
        }
        564 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3948 as i64);
            return 522;
        }
        565 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(566);
            return 41;
        }
        566 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 566));
            return 760;
        }
        567 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(55);
            ctx.phase = (ctx.phase + 37) & 0xFF;
            return 279;
        }
        568 => {
            ctx.entropy = ctx.entropy.rotate_left(11);
            ctx.phase ^= 56 as u8;
            return 998;
        }
        569 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[569 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 517;
        }
        570 => {
            ctx.residual = ctx.residual * 0.999 + 70 as f64 * 0.001;
            return 36;
        }
        571 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(3997 as i64);
            return 755;
        }
        572 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(573);
            return 274;
        }
        573 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 573));
            return 993;
        }
        574 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(62);
            ctx.phase = (ctx.phase + 58) & 0xFF;
            return 512;
        }
        575 => {
            ctx.entropy = ctx.entropy.rotate_left(18);
            ctx.phase ^= 63 as u8;
            return 31;
        }
        576 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[576 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 750;
        }
        577 => {
            ctx.residual = ctx.residual * 0.999 + 77 as f64 * 0.001;
            return 269;
        }
        578 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4046 as i64);
            return 988;
        }
        579 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(580);
            return 507;
        }
        580 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 580));
            return 26;
        }
        581 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(69);
            ctx.phase = (ctx.phase + 79) & 0xFF;
            return 745;
        }
        582 => {
            ctx.entropy = ctx.entropy.rotate_left(25);
            ctx.phase ^= 70 as u8;
            return 264;
        }
        583 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[583 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 983;
        }
        584 => {
            ctx.residual = ctx.residual * 0.999 + 84 as f64 * 0.001;
            return 502;
        }
        585 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4095 as i64);
            return 21;
        }
        586 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(587);
            return 740;
        }
        587 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 587));
            return 259;
        }
        588 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(76);
            ctx.phase = (ctx.phase + 100) & 0xFF;
            return 978;
        }
        589 => {
            ctx.entropy = ctx.entropy.rotate_left(1);
            ctx.phase ^= 77 as u8;
            return 497;
        }
        590 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[590 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 16;
        }
        591 => {
            ctx.residual = ctx.residual * 0.999 + 91 as f64 * 0.001;
            return 735;
        }
        592 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4144 as i64);
            return 254;
        }
        593 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(594);
            return 973;
        }
        594 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 594));
            return 492;
        }
        595 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(83);
            ctx.phase = (ctx.phase + 121) & 0xFF;
            return 11;
        }
        596 => {
            ctx.entropy = ctx.entropy.rotate_left(8);
            ctx.phase ^= 84 as u8;
            return 730;
        }
        597 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[597 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 249;
        }
        598 => {
            ctx.residual = ctx.residual * 0.999 + 98 as f64 * 0.001;
            return 968;
        }
        599 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4193 as i64);
            return 487;
        }
        600 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(601);
            return 6;
        }
        601 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 601));
            return 725;
        }
        602 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(90);
            ctx.phase = (ctx.phase + 14) & 0xFF;
            return 244;
        }
        603 => {
            ctx.entropy = ctx.entropy.rotate_left(15);
            ctx.phase ^= 91 as u8;
            return 963;
        }
        604 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[604 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 482;
        }
        605 => {
            ctx.residual = ctx.residual * 0.999 + 5 as f64 * 0.001;
            return 1;
        }
        606 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4242 as i64);
            return 720;
        }
        607 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(608);
            return 239;
        }
        608 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 608));
            return 958;
        }
        609 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(97);
            ctx.phase = (ctx.phase + 35) & 0xFF;
            return 477;
        }
        610 => {
            ctx.entropy = ctx.entropy.rotate_left(22);
            ctx.phase ^= 98 as u8;
            return 1196;
        }
        611 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[611 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 715;
        }
        612 => {
            ctx.residual = ctx.residual * 0.999 + 12 as f64 * 0.001;
            return 234;
        }
        613 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4291 as i64);
            return 953;
        }
        614 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(615);
            return 472;
        }
        615 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 615));
            return 1191;
        }
        616 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(104);
            ctx.phase = (ctx.phase + 56) & 0xFF;
            return 710;
        }
        617 => {
            ctx.entropy = ctx.entropy.rotate_left(29);
            ctx.phase ^= 105 as u8;
            return 229;
        }
        618 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[618 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 948;
        }
        619 => {
            ctx.residual = ctx.residual * 0.999 + 19 as f64 * 0.001;
            return 467;
        }
        620 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4340 as i64);
            return 1186;
        }
        621 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(622);
            return 705;
        }
        622 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 622));
            return 224;
        }
        623 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(111);
            ctx.phase = (ctx.phase + 77) & 0xFF;
            return 943;
        }
        624 => {
            ctx.entropy = ctx.entropy.rotate_left(5);
            ctx.phase ^= 112 as u8;
            return 462;
        }
        625 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[625 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1181;
        }
        626 => {
            ctx.residual = ctx.residual * 0.999 + 26 as f64 * 0.001;
            return 700;
        }
        627 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4389 as i64);
            return 219;
        }
        628 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(629);
            return 938;
        }
        629 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 629));
            return 457;
        }
        630 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(118);
            ctx.phase = (ctx.phase + 98) & 0xFF;
            return 1176;
        }
        631 => {
            ctx.entropy = ctx.entropy.rotate_left(12);
            ctx.phase ^= 119 as u8;
            return 695;
        }
        632 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[632 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 214;
        }
        633 => {
            ctx.residual = ctx.residual * 0.999 + 33 as f64 * 0.001;
            return 933;
        }
        634 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4438 as i64);
            return 452;
        }
        635 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(636);
            return 1171;
        }
        636 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 636));
            return 690;
        }
        637 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(125);
            ctx.phase = (ctx.phase + 119) & 0xFF;
            return 209;
        }
        638 => {
            ctx.entropy = ctx.entropy.rotate_left(19);
            ctx.phase ^= 126 as u8;
            return 928;
        }
        639 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[639 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 447;
        }
        640 => {
            ctx.residual = ctx.residual * 0.999 + 40 as f64 * 0.001;
            return 1166;
        }
        641 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4487 as i64);
            return 685;
        }
        642 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(643);
            return 204;
        }
        643 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 643));
            return 923;
        }
        644 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(132);
            ctx.phase = (ctx.phase + 12) & 0xFF;
            return 442;
        }
        645 => {
            ctx.entropy = ctx.entropy.rotate_left(26);
            ctx.phase ^= 133 as u8;
            return 1161;
        }
        646 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[646 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 680;
        }
        647 => {
            ctx.residual = ctx.residual * 0.999 + 47 as f64 * 0.001;
            return 199;
        }
        648 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4536 as i64);
            return 918;
        }
        649 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(650);
            return 437;
        }
        650 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 650));
            return 1156;
        }
        651 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(139);
            ctx.phase = (ctx.phase + 33) & 0xFF;
            return 675;
        }
        652 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 140 as u8;
            return 194;
        }
        653 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[653 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 913;
        }
        654 => {
            ctx.residual = ctx.residual * 0.999 + 54 as f64 * 0.001;
            return 432;
        }
        655 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4585 as i64);
            return 1151;
        }
        656 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(657);
            return 670;
        }
        657 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 657));
            return 189;
        }
        658 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(146);
            ctx.phase = (ctx.phase + 54) & 0xFF;
            return 908;
        }
        659 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 147 as u8;
            return 427;
        }
        660 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[660 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1146;
        }
        661 => {
            ctx.residual = ctx.residual * 0.999 + 61 as f64 * 0.001;
            return 665;
        }
        662 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4634 as i64);
            return 184;
        }
        663 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(664);
            return 903;
        }
        664 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 664));
            return 422;
        }
        665 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(153);
            ctx.phase = (ctx.phase + 75) & 0xFF;
            return 1141;
        }
        666 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 154 as u8;
            return 660;
        }
        667 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[667 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 179;
        }
        668 => {
            ctx.residual = ctx.residual * 0.999 + 68 as f64 * 0.001;
            return 898;
        }
        669 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4683 as i64);
            return 417;
        }
        670 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(671);
            return 1136;
        }
        671 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 671));
            return 655;
        }
        672 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(160);
            ctx.phase = (ctx.phase + 96) & 0xFF;
            return 174;
        }
        673 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 161 as u8;
            return 893;
        }
        674 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[674 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 412;
        }
        675 => {
            ctx.residual = ctx.residual * 0.999 + 75 as f64 * 0.001;
            return 1131;
        }
        676 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4732 as i64);
            return 650;
        }
        677 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(678);
            return 169;
        }
        678 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 678));
            return 888;
        }
        679 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(167);
            ctx.phase = (ctx.phase + 117) & 0xFF;
            return 407;
        }
        680 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 168 as u8;
            return 1126;
        }
        681 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[681 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 645;
        }
        682 => {
            ctx.residual = ctx.residual * 0.999 + 82 as f64 * 0.001;
            return 164;
        }
        683 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4781 as i64);
            return 883;
        }
        684 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(685);
            return 402;
        }
        685 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 685));
            return 1121;
        }
        686 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(174);
            ctx.phase = (ctx.phase + 10) & 0xFF;
            return 640;
        }
        687 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 175 as u8;
            return 159;
        }
        688 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[688 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 878;
        }
        689 => {
            ctx.residual = ctx.residual * 0.999 + 89 as f64 * 0.001;
            return 397;
        }
        690 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4830 as i64);
            return 1116;
        }
        691 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(692);
            return 635;
        }
        692 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 692));
            return 154;
        }
        693 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(181);
            ctx.phase = (ctx.phase + 31) & 0xFF;
            return 873;
        }
        694 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 182 as u8;
            return 392;
        }
        695 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[695 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1111;
        }
        696 => {
            ctx.residual = ctx.residual * 0.999 + 96 as f64 * 0.001;
            return 630;
        }
        697 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4879 as i64);
            return 149;
        }
        698 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(699);
            return 868;
        }
        699 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 699));
            return 387;
        }
        700 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(188);
            ctx.phase = (ctx.phase + 52) & 0xFF;
            return 1106;
        }
        701 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 189 as u8;
            return 625;
        }
        702 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[702 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 144;
        }
        703 => {
            ctx.residual = ctx.residual * 0.999 + 3 as f64 * 0.001;
            return 863;
        }
        704 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4928 as i64);
            return 382;
        }
        705 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(706);
            return 1101;
        }
        706 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 706));
            return 620;
        }
        707 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(195);
            ctx.phase = (ctx.phase + 73) & 0xFF;
            return 139;
        }
        708 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 196 as u8;
            return 858;
        }
        709 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[709 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 377;
        }
        710 => {
            ctx.residual = ctx.residual * 0.999 + 10 as f64 * 0.001;
            return 1096;
        }
        711 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(4977 as i64);
            return 615;
        }
        712 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(713);
            return 134;
        }
        713 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 713));
            return 853;
        }
        714 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(202);
            ctx.phase = (ctx.phase + 94) & 0xFF;
            return 372;
        }
        715 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 203 as u8;
            return 1091;
        }
        716 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[716 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 610;
        }
        717 => {
            ctx.residual = ctx.residual * 0.999 + 17 as f64 * 0.001;
            return 129;
        }
        718 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5026 as i64);
            return 848;
        }
        719 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(720);
            return 367;
        }
        720 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 720));
            return 1086;
        }
        721 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(209);
            ctx.phase = (ctx.phase + 115) & 0xFF;
            return 605;
        }
        722 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 210 as u8;
            return 124;
        }
        723 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[723 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 843;
        }
        724 => {
            ctx.residual = ctx.residual * 0.999 + 24 as f64 * 0.001;
            return 362;
        }
        725 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5075 as i64);
            return 1081;
        }
        726 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(727);
            return 600;
        }
        727 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 727));
            return 119;
        }
        728 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(216);
            ctx.phase = (ctx.phase + 8) & 0xFF;
            return 838;
        }
        729 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 217 as u8;
            return 357;
        }
        730 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[730 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1076;
        }
        731 => {
            ctx.residual = ctx.residual * 0.999 + 31 as f64 * 0.001;
            return 595;
        }
        732 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5124 as i64);
            return 114;
        }
        733 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(734);
            return 833;
        }
        734 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 734));
            return 352;
        }
        735 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(223);
            ctx.phase = (ctx.phase + 29) & 0xFF;
            return 1071;
        }
        736 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 224 as u8;
            return 590;
        }
        737 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[737 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 109;
        }
        738 => {
            ctx.residual = ctx.residual * 0.999 + 38 as f64 * 0.001;
            return 828;
        }
        739 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5173 as i64);
            return 347;
        }
        740 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(741);
            return 1066;
        }
        741 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 741));
            return 585;
        }
        742 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(230);
            ctx.phase = (ctx.phase + 50) & 0xFF;
            return 104;
        }
        743 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 231 as u8;
            return 823;
        }
        744 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[744 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 342;
        }
        745 => {
            ctx.residual = ctx.residual * 0.999 + 45 as f64 * 0.001;
            return 1061;
        }
        746 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5222 as i64);
            return 580;
        }
        747 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(748);
            return 99;
        }
        748 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 748));
            return 818;
        }
        749 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(237);
            ctx.phase = (ctx.phase + 71) & 0xFF;
            return 337;
        }
        750 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 238 as u8;
            return 1056;
        }
        751 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[751 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 575;
        }
        752 => {
            ctx.residual = ctx.residual * 0.999 + 52 as f64 * 0.001;
            return 94;
        }
        753 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5271 as i64);
            return 813;
        }
        754 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(755);
            return 332;
        }
        755 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 755));
            return 1051;
        }
        756 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(244);
            ctx.phase = (ctx.phase + 92) & 0xFF;
            return 570;
        }
        757 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 245 as u8;
            return 89;
        }
        758 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[758 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 808;
        }
        759 => {
            ctx.residual = ctx.residual * 0.999 + 59 as f64 * 0.001;
            return 327;
        }
        760 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5320 as i64);
            return 1046;
        }
        761 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(762);
            return 565;
        }
        762 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 762));
            return 84;
        }
        763 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(251);
            ctx.phase = (ctx.phase + 113) & 0xFF;
            return 803;
        }
        764 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 252 as u8;
            return 322;
        }
        765 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[765 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1041;
        }
        766 => {
            ctx.residual = ctx.residual * 0.999 + 66 as f64 * 0.001;
            return 560;
        }
        767 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5369 as i64);
            return 79;
        }
        768 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(769);
            return 798;
        }
        769 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 769));
            return 317;
        }
        770 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(2);
            ctx.phase = (ctx.phase + 6) & 0xFF;
            return 1036;
        }
        771 => {
            ctx.entropy = ctx.entropy.rotate_left(28);
            ctx.phase ^= 3 as u8;
            return 555;
        }
        772 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[772 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 74;
        }
        773 => {
            ctx.residual = ctx.residual * 0.999 + 73 as f64 * 0.001;
            return 793;
        }
        774 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5418 as i64);
            return 312;
        }
        775 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(776);
            return 1031;
        }
        776 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 776));
            return 550;
        }
        777 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(9);
            ctx.phase = (ctx.phase + 27) & 0xFF;
            return 69;
        }
        778 => {
            ctx.entropy = ctx.entropy.rotate_left(4);
            ctx.phase ^= 10 as u8;
            return 788;
        }
        779 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[779 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 307;
        }
        780 => {
            ctx.residual = ctx.residual * 0.999 + 80 as f64 * 0.001;
            return 1026;
        }
        781 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5467 as i64);
            return 545;
        }
        782 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(783);
            return 64;
        }
        783 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 783));
            return 783;
        }
        784 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(16);
            ctx.phase = (ctx.phase + 48) & 0xFF;
            return 302;
        }
        785 => {
            ctx.entropy = ctx.entropy.rotate_left(11);
            ctx.phase ^= 17 as u8;
            return 1021;
        }
        786 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[786 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 540;
        }
        787 => {
            ctx.residual = ctx.residual * 0.999 + 87 as f64 * 0.001;
            return 59;
        }
        788 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5516 as i64);
            return 778;
        }
        789 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(790);
            return 297;
        }
        790 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 790));
            return 1016;
        }
        791 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(23);
            ctx.phase = (ctx.phase + 69) & 0xFF;
            return 535;
        }
        792 => {
            ctx.entropy = ctx.entropy.rotate_left(18);
            ctx.phase ^= 24 as u8;
            return 54;
        }
        793 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[793 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 773;
        }
        794 => {
            ctx.residual = ctx.residual * 0.999 + 94 as f64 * 0.001;
            return 292;
        }
        795 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5565 as i64);
            return 1011;
        }
        796 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(797);
            return 530;
        }
        797 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 797));
            return 49;
        }
        798 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(30);
            ctx.phase = (ctx.phase + 90) & 0xFF;
            return 768;
        }
        799 => {
            ctx.entropy = ctx.entropy.rotate_left(25);
            ctx.phase ^= 31 as u8;
            return 287;
        }
        800 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[800 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1006;
        }
        801 => {
            ctx.residual = ctx.residual * 0.999 + 1 as f64 * 0.001;
            return 525;
        }
        802 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5614 as i64);
            return 44;
        }
        803 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(804);
            return 763;
        }
        804 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 804));
            return 282;
        }
        805 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(37);
            ctx.phase = (ctx.phase + 111) & 0xFF;
            return 1001;
        }
        806 => {
            ctx.entropy = ctx.entropy.rotate_left(1);
            ctx.phase ^= 38 as u8;
            return 520;
        }
        807 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[807 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 39;
        }
        808 => {
            ctx.residual = ctx.residual * 0.999 + 8 as f64 * 0.001;
            return 758;
        }
        809 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5663 as i64);
            return 277;
        }
        810 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(811);
            return 996;
        }
        811 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 811));
            return 515;
        }
        812 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(44);
            ctx.phase = (ctx.phase + 4) & 0xFF;
            return 34;
        }
        813 => {
            ctx.entropy = ctx.entropy.rotate_left(8);
            ctx.phase ^= 45 as u8;
            return 753;
        }
        814 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[814 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 272;
        }
        815 => {
            ctx.residual = ctx.residual * 0.999 + 15 as f64 * 0.001;
            return 991;
        }
        816 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5712 as i64);
            return 510;
        }
        817 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(818);
            return 29;
        }
        818 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 818));
            return 748;
        }
        819 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(51);
            ctx.phase = (ctx.phase + 25) & 0xFF;
            return 267;
        }
        820 => {
            ctx.entropy = ctx.entropy.rotate_left(15);
            ctx.phase ^= 52 as u8;
            return 986;
        }
        821 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[821 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 505;
        }
        822 => {
            ctx.residual = ctx.residual * 0.999 + 22 as f64 * 0.001;
            return 24;
        }
        823 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5761 as i64);
            return 743;
        }
        824 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(825);
            return 262;
        }
        825 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 825));
            return 981;
        }
        826 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(58);
            ctx.phase = (ctx.phase + 46) & 0xFF;
            return 500;
        }
        827 => {
            ctx.entropy = ctx.entropy.rotate_left(22);
            ctx.phase ^= 59 as u8;
            return 19;
        }
        828 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[828 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 738;
        }
        829 => {
            ctx.residual = ctx.residual * 0.999 + 29 as f64 * 0.001;
            return 257;
        }
        830 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5810 as i64);
            return 976;
        }
        831 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(832);
            return 495;
        }
        832 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 832));
            return 14;
        }
        833 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(65);
            ctx.phase = (ctx.phase + 67) & 0xFF;
            return 733;
        }
        834 => {
            ctx.entropy = ctx.entropy.rotate_left(29);
            ctx.phase ^= 66 as u8;
            return 252;
        }
        835 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[835 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 971;
        }
        836 => {
            ctx.residual = ctx.residual * 0.999 + 36 as f64 * 0.001;
            return 490;
        }
        837 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5859 as i64);
            return 9;
        }
        838 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(839);
            return 728;
        }
        839 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 839));
            return 247;
        }
        840 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(72);
            ctx.phase = (ctx.phase + 88) & 0xFF;
            return 966;
        }
        841 => {
            ctx.entropy = ctx.entropy.rotate_left(5);
            ctx.phase ^= 73 as u8;
            return 485;
        }
        842 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[842 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 4;
        }
        843 => {
            ctx.residual = ctx.residual * 0.999 + 43 as f64 * 0.001;
            return 723;
        }
        844 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5908 as i64);
            return 242;
        }
        845 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(846);
            return 961;
        }
        846 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 846));
            return 480;
        }
        847 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(79);
            ctx.phase = (ctx.phase + 109) & 0xFF;
            return 1199;
        }
        848 => {
            ctx.entropy = ctx.entropy.rotate_left(12);
            ctx.phase ^= 80 as u8;
            return 718;
        }
        849 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[849 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 237;
        }
        850 => {
            ctx.residual = ctx.residual * 0.999 + 50 as f64 * 0.001;
            return 956;
        }
        851 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(5957 as i64);
            return 475;
        }
        852 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(853);
            return 1194;
        }
        853 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 853));
            return 713;
        }
        854 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(86);
            ctx.phase = (ctx.phase + 2) & 0xFF;
            return 232;
        }
        855 => {
            ctx.entropy = ctx.entropy.rotate_left(19);
            ctx.phase ^= 87 as u8;
            return 951;
        }
        856 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[856 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 470;
        }
        857 => {
            ctx.residual = ctx.residual * 0.999 + 57 as f64 * 0.001;
            return 1189;
        }
        858 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6006 as i64);
            return 708;
        }
        859 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(860);
            return 227;
        }
        860 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 860));
            return 946;
        }
        861 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(93);
            ctx.phase = (ctx.phase + 23) & 0xFF;
            return 465;
        }
        862 => {
            ctx.entropy = ctx.entropy.rotate_left(26);
            ctx.phase ^= 94 as u8;
            return 1184;
        }
        863 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[863 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 703;
        }
        864 => {
            ctx.residual = ctx.residual * 0.999 + 64 as f64 * 0.001;
            return 222;
        }
        865 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6055 as i64);
            return 941;
        }
        866 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(867);
            return 460;
        }
        867 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 867));
            return 1179;
        }
        868 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(100);
            ctx.phase = (ctx.phase + 44) & 0xFF;
            return 698;
        }
        869 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 101 as u8;
            return 217;
        }
        870 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[870 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 936;
        }
        871 => {
            ctx.residual = ctx.residual * 0.999 + 71 as f64 * 0.001;
            return 455;
        }
        872 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6104 as i64);
            return 1174;
        }
        873 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(874);
            return 693;
        }
        874 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 874));
            return 212;
        }
        875 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(107);
            ctx.phase = (ctx.phase + 65) & 0xFF;
            return 931;
        }
        876 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 108 as u8;
            return 450;
        }
        877 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[877 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1169;
        }
        878 => {
            ctx.residual = ctx.residual * 0.999 + 78 as f64 * 0.001;
            return 688;
        }
        879 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6153 as i64);
            return 207;
        }
        880 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(881);
            return 926;
        }
        881 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 881));
            return 445;
        }
        882 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(114);
            ctx.phase = (ctx.phase + 86) & 0xFF;
            return 1164;
        }
        883 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 115 as u8;
            return 683;
        }
        884 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[884 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 202;
        }
        885 => {
            ctx.residual = ctx.residual * 0.999 + 85 as f64 * 0.001;
            return 921;
        }
        886 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6202 as i64);
            return 440;
        }
        887 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(888);
            return 1159;
        }
        888 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 888));
            return 678;
        }
        889 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(121);
            ctx.phase = (ctx.phase + 107) & 0xFF;
            return 197;
        }
        890 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 122 as u8;
            return 916;
        }
        891 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[891 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 435;
        }
        892 => {
            ctx.residual = ctx.residual * 0.999 + 92 as f64 * 0.001;
            return 1154;
        }
        893 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6251 as i64);
            return 673;
        }
        894 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(895);
            return 192;
        }
        895 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 895));
            return 911;
        }
        896 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(128);
            ctx.phase = (ctx.phase + 0) & 0xFF;
            return 430;
        }
        897 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 129 as u8;
            return 1149;
        }
        898 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[898 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 668;
        }
        899 => {
            ctx.residual = ctx.residual * 0.999 + 99 as f64 * 0.001;
            return 187;
        }
        900 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6300 as i64);
            return 906;
        }
        901 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(902);
            return 425;
        }
        902 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 902));
            return 1144;
        }
        903 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(135);
            ctx.phase = (ctx.phase + 21) & 0xFF;
            return 663;
        }
        904 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 136 as u8;
            return 182;
        }
        905 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[905 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 901;
        }
        906 => {
            ctx.residual = ctx.residual * 0.999 + 6 as f64 * 0.001;
            return 420;
        }
        907 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6349 as i64);
            return 1139;
        }
        908 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(909);
            return 658;
        }
        909 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 909));
            return 177;
        }
        910 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(142);
            ctx.phase = (ctx.phase + 42) & 0xFF;
            return 896;
        }
        911 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 143 as u8;
            return 415;
        }
        912 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[912 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1134;
        }
        913 => {
            ctx.residual = ctx.residual * 0.999 + 13 as f64 * 0.001;
            return 653;
        }
        914 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6398 as i64);
            return 172;
        }
        915 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(916);
            return 891;
        }
        916 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 916));
            return 410;
        }
        917 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(149);
            ctx.phase = (ctx.phase + 63) & 0xFF;
            return 1129;
        }
        918 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 150 as u8;
            return 648;
        }
        919 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[919 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 167;
        }
        920 => {
            ctx.residual = ctx.residual * 0.999 + 20 as f64 * 0.001;
            return 886;
        }
        921 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6447 as i64);
            return 405;
        }
        922 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(923);
            return 1124;
        }
        923 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 923));
            return 643;
        }
        924 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(156);
            ctx.phase = (ctx.phase + 84) & 0xFF;
            return 162;
        }
        925 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 157 as u8;
            return 881;
        }
        926 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[926 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 400;
        }
        927 => {
            ctx.residual = ctx.residual * 0.999 + 27 as f64 * 0.001;
            return 1119;
        }
        928 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6496 as i64);
            return 638;
        }
        929 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(930);
            return 157;
        }
        930 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 930));
            return 876;
        }
        931 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(163);
            ctx.phase = (ctx.phase + 105) & 0xFF;
            return 395;
        }
        932 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 164 as u8;
            return 1114;
        }
        933 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[933 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 633;
        }
        934 => {
            ctx.residual = ctx.residual * 0.999 + 34 as f64 * 0.001;
            return 152;
        }
        935 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6545 as i64);
            return 871;
        }
        936 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(937);
            return 390;
        }
        937 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 937));
            return 1109;
        }
        938 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(170);
            ctx.phase = (ctx.phase + 126) & 0xFF;
            return 628;
        }
        939 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 171 as u8;
            return 147;
        }
        940 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[940 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 866;
        }
        941 => {
            ctx.residual = ctx.residual * 0.999 + 41 as f64 * 0.001;
            return 385;
        }
        942 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6594 as i64);
            return 1104;
        }
        943 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(944);
            return 623;
        }
        944 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 944));
            return 142;
        }
        945 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(177);
            ctx.phase = (ctx.phase + 19) & 0xFF;
            return 861;
        }
        946 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 178 as u8;
            return 380;
        }
        947 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[947 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1099;
        }
        948 => {
            ctx.residual = ctx.residual * 0.999 + 48 as f64 * 0.001;
            return 618;
        }
        949 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6643 as i64);
            return 137;
        }
        950 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(951);
            return 856;
        }
        951 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 951));
            return 375;
        }
        952 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(184);
            ctx.phase = (ctx.phase + 40) & 0xFF;
            return 1094;
        }
        953 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 185 as u8;
            return 613;
        }
        954 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[954 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 132;
        }
        955 => {
            ctx.residual = ctx.residual * 0.999 + 55 as f64 * 0.001;
            return 851;
        }
        956 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6692 as i64);
            return 370;
        }
        957 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(958);
            return 1089;
        }
        958 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 958));
            return 608;
        }
        959 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(191);
            ctx.phase = (ctx.phase + 61) & 0xFF;
            return 127;
        }
        960 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 192 as u8;
            return 846;
        }
        961 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[961 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 365;
        }
        962 => {
            ctx.residual = ctx.residual * 0.999 + 62 as f64 * 0.001;
            return 1084;
        }
        963 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6741 as i64);
            return 603;
        }
        964 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(965);
            return 122;
        }
        965 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 965));
            return 841;
        }
        966 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(198);
            ctx.phase = (ctx.phase + 82) & 0xFF;
            return 360;
        }
        967 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 199 as u8;
            return 1079;
        }
        968 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[968 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 598;
        }
        969 => {
            ctx.residual = ctx.residual * 0.999 + 69 as f64 * 0.001;
            return 117;
        }
        970 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6790 as i64);
            return 836;
        }
        971 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(972);
            return 355;
        }
        972 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 972));
            return 1074;
        }
        973 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(205);
            ctx.phase = (ctx.phase + 103) & 0xFF;
            return 593;
        }
        974 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 206 as u8;
            return 112;
        }
        975 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[975 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 831;
        }
        976 => {
            ctx.residual = ctx.residual * 0.999 + 76 as f64 * 0.001;
            return 350;
        }
        977 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6839 as i64);
            return 1069;
        }
        978 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(979);
            return 588;
        }
        979 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 979));
            return 107;
        }
        980 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(212);
            ctx.phase = (ctx.phase + 124) & 0xFF;
            return 826;
        }
        981 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 213 as u8;
            return 345;
        }
        982 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[982 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1064;
        }
        983 => {
            ctx.residual = ctx.residual * 0.999 + 83 as f64 * 0.001;
            return 583;
        }
        984 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6888 as i64);
            return 102;
        }
        985 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(986);
            return 821;
        }
        986 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 986));
            return 340;
        }
        987 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(219);
            ctx.phase = (ctx.phase + 17) & 0xFF;
            return 1059;
        }
        988 => {
            ctx.entropy = ctx.entropy.rotate_left(28);
            ctx.phase ^= 220 as u8;
            return 578;
        }
        989 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[989 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 97;
        }
        990 => {
            ctx.residual = ctx.residual * 0.999 + 90 as f64 * 0.001;
            return 816;
        }
        991 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6937 as i64);
            return 335;
        }
        992 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(993);
            return 1054;
        }
        993 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 993));
            return 573;
        }
        994 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(226);
            ctx.phase = (ctx.phase + 38) & 0xFF;
            return 92;
        }
        995 => {
            ctx.entropy = ctx.entropy.rotate_left(4);
            ctx.phase ^= 227 as u8;
            return 811;
        }
        996 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[996 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 330;
        }
        997 => {
            ctx.residual = ctx.residual * 0.999 + 97 as f64 * 0.001;
            return 1049;
        }
        998 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(6986 as i64);
            return 568;
        }
        999 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1000);
            return 87;
        }
        1000 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1000));
            return 806;
        }
        1001 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(233);
            ctx.phase = (ctx.phase + 59) & 0xFF;
            return 325;
        }
        1002 => {
            ctx.entropy = ctx.entropy.rotate_left(11);
            ctx.phase ^= 234 as u8;
            return 1044;
        }
        1003 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1003 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 563;
        }
        1004 => {
            ctx.residual = ctx.residual * 0.999 + 4 as f64 * 0.001;
            return 82;
        }
        1005 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7035 as i64);
            return 801;
        }
        1006 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1007);
            return 320;
        }
        1007 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1007));
            return 1039;
        }
        1008 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(240);
            ctx.phase = (ctx.phase + 80) & 0xFF;
            return 558;
        }
        1009 => {
            ctx.entropy = ctx.entropy.rotate_left(18);
            ctx.phase ^= 241 as u8;
            return 77;
        }
        1010 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1010 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 796;
        }
        1011 => {
            ctx.residual = ctx.residual * 0.999 + 11 as f64 * 0.001;
            return 315;
        }
        1012 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7084 as i64);
            return 1034;
        }
        1013 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1014);
            return 553;
        }
        1014 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1014));
            return 72;
        }
        1015 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(247);
            ctx.phase = (ctx.phase + 101) & 0xFF;
            return 791;
        }
        1016 => {
            ctx.entropy = ctx.entropy.rotate_left(25);
            ctx.phase ^= 248 as u8;
            return 310;
        }
        1017 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1017 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1029;
        }
        1018 => {
            ctx.residual = ctx.residual * 0.999 + 18 as f64 * 0.001;
            return 548;
        }
        1019 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7133 as i64);
            return 67;
        }
        1020 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1021);
            return 786;
        }
        1021 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1021));
            return 305;
        }
        1022 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(254);
            ctx.phase = (ctx.phase + 122) & 0xFF;
            return 1024;
        }
        1023 => {
            ctx.entropy = ctx.entropy.rotate_left(1);
            ctx.phase ^= 255 as u8;
            return 543;
        }
        1024 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1024 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 62;
        }
        1025 => {
            ctx.residual = ctx.residual * 0.999 + 25 as f64 * 0.001;
            return 781;
        }
        1026 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7182 as i64);
            return 300;
        }
        1027 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1028);
            return 1019;
        }
        1028 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1028));
            return 538;
        }
        1029 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(5);
            ctx.phase = (ctx.phase + 15) & 0xFF;
            return 57;
        }
        1030 => {
            ctx.entropy = ctx.entropy.rotate_left(8);
            ctx.phase ^= 6 as u8;
            return 776;
        }
        1031 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1031 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 295;
        }
        1032 => {
            ctx.residual = ctx.residual * 0.999 + 32 as f64 * 0.001;
            return 1014;
        }
        1033 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7231 as i64);
            return 533;
        }
        1034 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1035);
            return 52;
        }
        1035 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1035));
            return 771;
        }
        1036 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(12);
            ctx.phase = (ctx.phase + 36) & 0xFF;
            return 290;
        }
        1037 => {
            ctx.entropy = ctx.entropy.rotate_left(15);
            ctx.phase ^= 13 as u8;
            return 1009;
        }
        1038 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1038 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 528;
        }
        1039 => {
            ctx.residual = ctx.residual * 0.999 + 39 as f64 * 0.001;
            return 47;
        }
        1040 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7280 as i64);
            return 766;
        }
        1041 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1042);
            return 285;
        }
        1042 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1042));
            return 1004;
        }
        1043 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(19);
            ctx.phase = (ctx.phase + 57) & 0xFF;
            return 523;
        }
        1044 => {
            ctx.entropy = ctx.entropy.rotate_left(22);
            ctx.phase ^= 20 as u8;
            return 42;
        }
        1045 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1045 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 761;
        }
        1046 => {
            ctx.residual = ctx.residual * 0.999 + 46 as f64 * 0.001;
            return 280;
        }
        1047 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7329 as i64);
            return 999;
        }
        1048 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1049);
            return 518;
        }
        1049 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1049));
            return 37;
        }
        1050 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(26);
            ctx.phase = (ctx.phase + 78) & 0xFF;
            return 756;
        }
        1051 => {
            ctx.entropy = ctx.entropy.rotate_left(29);
            ctx.phase ^= 27 as u8;
            return 275;
        }
        1052 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1052 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 994;
        }
        1053 => {
            ctx.residual = ctx.residual * 0.999 + 53 as f64 * 0.001;
            return 513;
        }
        1054 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7378 as i64);
            return 32;
        }
        1055 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1056);
            return 751;
        }
        1056 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1056));
            return 270;
        }
        1057 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(33);
            ctx.phase = (ctx.phase + 99) & 0xFF;
            return 989;
        }
        1058 => {
            ctx.entropy = ctx.entropy.rotate_left(5);
            ctx.phase ^= 34 as u8;
            return 508;
        }
        1059 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1059 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 27;
        }
        1060 => {
            ctx.residual = ctx.residual * 0.999 + 60 as f64 * 0.001;
            return 746;
        }
        1061 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7427 as i64);
            return 265;
        }
        1062 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1063);
            return 984;
        }
        1063 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1063));
            return 503;
        }
        1064 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(40);
            ctx.phase = (ctx.phase + 120) & 0xFF;
            return 22;
        }
        1065 => {
            ctx.entropy = ctx.entropy.rotate_left(12);
            ctx.phase ^= 41 as u8;
            return 741;
        }
        1066 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1066 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 260;
        }
        1067 => {
            ctx.residual = ctx.residual * 0.999 + 67 as f64 * 0.001;
            return 979;
        }
        1068 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7476 as i64);
            return 498;
        }
        1069 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1070);
            return 17;
        }
        1070 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1070));
            return 736;
        }
        1071 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(47);
            ctx.phase = (ctx.phase + 13) & 0xFF;
            return 255;
        }
        1072 => {
            ctx.entropy = ctx.entropy.rotate_left(19);
            ctx.phase ^= 48 as u8;
            return 974;
        }
        1073 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1073 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 493;
        }
        1074 => {
            ctx.residual = ctx.residual * 0.999 + 74 as f64 * 0.001;
            return 12;
        }
        1075 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7525 as i64);
            return 731;
        }
        1076 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1077);
            return 250;
        }
        1077 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1077));
            return 969;
        }
        1078 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(54);
            ctx.phase = (ctx.phase + 34) & 0xFF;
            return 488;
        }
        1079 => {
            ctx.entropy = ctx.entropy.rotate_left(26);
            ctx.phase ^= 55 as u8;
            return 7;
        }
        1080 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1080 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 726;
        }
        1081 => {
            ctx.residual = ctx.residual * 0.999 + 81 as f64 * 0.001;
            return 245;
        }
        1082 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7574 as i64);
            return 964;
        }
        1083 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1084);
            return 483;
        }
        1084 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1084));
            return 2;
        }
        1085 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(61);
            ctx.phase = (ctx.phase + 55) & 0xFF;
            return 721;
        }
        1086 => {
            ctx.entropy = ctx.entropy.rotate_left(2);
            ctx.phase ^= 62 as u8;
            return 240;
        }
        1087 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1087 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 959;
        }
        1088 => {
            ctx.residual = ctx.residual * 0.999 + 88 as f64 * 0.001;
            return 478;
        }
        1089 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7623 as i64);
            return 1197;
        }
        1090 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1091);
            return 716;
        }
        1091 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1091));
            return 235;
        }
        1092 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(68);
            ctx.phase = (ctx.phase + 76) & 0xFF;
            return 954;
        }
        1093 => {
            ctx.entropy = ctx.entropy.rotate_left(9);
            ctx.phase ^= 69 as u8;
            return 473;
        }
        1094 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1094 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1192;
        }
        1095 => {
            ctx.residual = ctx.residual * 0.999 + 95 as f64 * 0.001;
            return 711;
        }
        1096 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7672 as i64);
            return 230;
        }
        1097 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1098);
            return 949;
        }
        1098 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1098));
            return 468;
        }
        1099 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(75);
            ctx.phase = (ctx.phase + 97) & 0xFF;
            return 1187;
        }
        1100 => {
            ctx.entropy = ctx.entropy.rotate_left(16);
            ctx.phase ^= 76 as u8;
            return 706;
        }
        1101 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1101 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 225;
        }
        1102 => {
            ctx.residual = ctx.residual * 0.999 + 2 as f64 * 0.001;
            return 944;
        }
        1103 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7721 as i64);
            return 463;
        }
        1104 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1105);
            return 1182;
        }
        1105 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1105));
            return 701;
        }
        1106 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(82);
            ctx.phase = (ctx.phase + 118) & 0xFF;
            return 220;
        }
        1107 => {
            ctx.entropy = ctx.entropy.rotate_left(23);
            ctx.phase ^= 83 as u8;
            return 939;
        }
        1108 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1108 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 458;
        }
        1109 => {
            ctx.residual = ctx.residual * 0.999 + 9 as f64 * 0.001;
            return 1177;
        }
        1110 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7770 as i64);
            return 696;
        }
        1111 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1112);
            return 215;
        }
        1112 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1112));
            return 934;
        }
        1113 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(89);
            ctx.phase = (ctx.phase + 11) & 0xFF;
            return 453;
        }
        1114 => {
            ctx.entropy = ctx.entropy.rotate_left(30);
            ctx.phase ^= 90 as u8;
            return 1172;
        }
        1115 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1115 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 691;
        }
        1116 => {
            ctx.residual = ctx.residual * 0.999 + 16 as f64 * 0.001;
            return 210;
        }
        1117 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7819 as i64);
            return 929;
        }
        1118 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1119);
            return 448;
        }
        1119 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1119));
            return 1167;
        }
        1120 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(96);
            ctx.phase = (ctx.phase + 32) & 0xFF;
            return 686;
        }
        1121 => {
            ctx.entropy = ctx.entropy.rotate_left(6);
            ctx.phase ^= 97 as u8;
            return 205;
        }
        1122 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1122 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 924;
        }
        1123 => {
            ctx.residual = ctx.residual * 0.999 + 23 as f64 * 0.001;
            return 443;
        }
        1124 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7868 as i64);
            return 1162;
        }
        1125 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1126);
            return 681;
        }
        1126 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1126));
            return 200;
        }
        1127 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(103);
            ctx.phase = (ctx.phase + 53) & 0xFF;
            return 919;
        }
        1128 => {
            ctx.entropy = ctx.entropy.rotate_left(13);
            ctx.phase ^= 104 as u8;
            return 438;
        }
        1129 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1129 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1157;
        }
        1130 => {
            ctx.residual = ctx.residual * 0.999 + 30 as f64 * 0.001;
            return 676;
        }
        1131 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7917 as i64);
            return 195;
        }
        1132 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1133);
            return 914;
        }
        1133 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1133));
            return 433;
        }
        1134 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(110);
            ctx.phase = (ctx.phase + 74) & 0xFF;
            return 1152;
        }
        1135 => {
            ctx.entropy = ctx.entropy.rotate_left(20);
            ctx.phase ^= 111 as u8;
            return 671;
        }
        1136 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1136 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 190;
        }
        1137 => {
            ctx.residual = ctx.residual * 0.999 + 37 as f64 * 0.001;
            return 909;
        }
        1138 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(7966 as i64);
            return 428;
        }
        1139 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1140);
            return 1147;
        }
        1140 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1140));
            return 666;
        }
        1141 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(117);
            ctx.phase = (ctx.phase + 95) & 0xFF;
            return 185;
        }
        1142 => {
            ctx.entropy = ctx.entropy.rotate_left(27);
            ctx.phase ^= 118 as u8;
            return 904;
        }
        1143 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1143 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 423;
        }
        1144 => {
            ctx.residual = ctx.residual * 0.999 + 44 as f64 * 0.001;
            return 1142;
        }
        1145 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8015 as i64);
            return 661;
        }
        1146 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1147);
            return 180;
        }
        1147 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1147));
            return 899;
        }
        1148 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(124);
            ctx.phase = (ctx.phase + 116) & 0xFF;
            return 418;
        }
        1149 => {
            ctx.entropy = ctx.entropy.rotate_left(3);
            ctx.phase ^= 125 as u8;
            return 1137;
        }
        1150 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1150 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 656;
        }
        1151 => {
            ctx.residual = ctx.residual * 0.999 + 51 as f64 * 0.001;
            return 175;
        }
        1152 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8064 as i64);
            return 894;
        }
        1153 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1154);
            return 413;
        }
        1154 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1154));
            return 1132;
        }
        1155 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(131);
            ctx.phase = (ctx.phase + 9) & 0xFF;
            return 651;
        }
        1156 => {
            ctx.entropy = ctx.entropy.rotate_left(10);
            ctx.phase ^= 132 as u8;
            return 170;
        }
        1157 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1157 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 889;
        }
        1158 => {
            ctx.residual = ctx.residual * 0.999 + 58 as f64 * 0.001;
            return 408;
        }
        1159 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8113 as i64);
            return 1127;
        }
        1160 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1161);
            return 646;
        }
        1161 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1161));
            return 165;
        }
        1162 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(138);
            ctx.phase = (ctx.phase + 30) & 0xFF;
            return 884;
        }
        1163 => {
            ctx.entropy = ctx.entropy.rotate_left(17);
            ctx.phase ^= 139 as u8;
            return 403;
        }
        1164 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1164 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1122;
        }
        1165 => {
            ctx.residual = ctx.residual * 0.999 + 65 as f64 * 0.001;
            return 641;
        }
        1166 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8162 as i64);
            return 160;
        }
        1167 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1168);
            return 879;
        }
        1168 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1168));
            return 398;
        }
        1169 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(145);
            ctx.phase = (ctx.phase + 51) & 0xFF;
            return 1117;
        }
        1170 => {
            ctx.entropy = ctx.entropy.rotate_left(24);
            ctx.phase ^= 146 as u8;
            return 636;
        }
        1171 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1171 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 155;
        }
        1172 => {
            ctx.residual = ctx.residual * 0.999 + 72 as f64 * 0.001;
            return 874;
        }
        1173 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8211 as i64);
            return 393;
        }
        1174 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1175);
            return 1112;
        }
        1175 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1175));
            return 631;
        }
        1176 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(152);
            ctx.phase = (ctx.phase + 72) & 0xFF;
            return 150;
        }
        1177 => {
            ctx.entropy = ctx.entropy.rotate_left(31);
            ctx.phase ^= 153 as u8;
            return 869;
        }
        1178 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1178 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 388;
        }
        1179 => {
            ctx.residual = ctx.residual * 0.999 + 79 as f64 * 0.001;
            return 1107;
        }
        1180 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8260 as i64);
            return 626;
        }
        1181 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1182);
            return 145;
        }
        1182 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1182));
            return 864;
        }
        1183 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(159);
            ctx.phase = (ctx.phase + 93) & 0xFF;
            return 383;
        }
        1184 => {
            ctx.entropy = ctx.entropy.rotate_left(7);
            ctx.phase ^= 160 as u8;
            return 1102;
        }
        1185 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1185 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 621;
        }
        1186 => {
            ctx.residual = ctx.residual * 0.999 + 86 as f64 * 0.001;
            return 140;
        }
        1187 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8309 as i64);
            return 859;
        }
        1188 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1189);
            return 378;
        }
        1189 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1189));
            return 1097;
        }
        1190 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(166);
            ctx.phase = (ctx.phase + 114) & 0xFF;
            return 616;
        }
        1191 => {
            ctx.entropy = ctx.entropy.rotate_left(14);
            ctx.phase ^= 167 as u8;
            return 135;
        }
        1192 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1192 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 854;
        }
        1193 => {
            ctx.residual = ctx.residual * 0.999 + 93 as f64 * 0.001;
            return 373;
        }
        1194 => {
            ctx.wave_delta = ctx.wave_delta.wrapping_add(8358 as i64);
            return 1092;
        }
        1195 => {
            ctx.state_hash = ctx.state_hash.wrapping_mul(6364136223846793005).wrapping_add(1196);
            return 611;
        }
        1196 => {
            core::hint::black_box((ctx.tick_count, ctx.entropy, 1196));
            return 130;
        }
        1197 => {
            ctx.tick_count = ctx.tick_count.wrapping_add(173);
            ctx.phase = (ctx.phase + 7) & 0xFF;
            return 849;
        }
        1198 => {
            ctx.entropy = ctx.entropy.rotate_left(21);
            ctx.phase ^= 174 as u8;
            return 368;
        }
        1199 => {
            if !ctx.input_buffer.is_empty() {
                let b = ctx.input_buffer[1199 % ctx.input_buffer.len()];
                ctx.entropy ^= b as u64;
            }
            return 1087;
        }
        _ => return 0,
    }
}

#[allow(dead_code)]
pub const GOTO_STATE_COUNT: usize = 1200;
