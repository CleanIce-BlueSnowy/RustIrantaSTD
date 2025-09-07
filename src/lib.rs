#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_int8(val: i8) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_uint8(val: u8) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_int16(val: i16) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_uint16(val: u16) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_int32(val: i32) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_uint32(val: u32) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_int64(val: i64) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_uint64(val: u64) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_int128(val_ptr: *const i128) {
    let val = unsafe { *val_ptr };
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_uint128(val_ptr: *const u128) {
    let val = unsafe { *val_ptr };
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_float32(val: f32) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_print_float64(val: f64) {
    print!("{}", val);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_println() {
    println!();
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_math_pow_int8(base: i8, power: i8) -> i8 {
    if base == 0 && power == 0 {
        panic!("Cannot calculate 0 ** 0.");
    }
    let mut res = 1_i8;
    for _ in 0..power {
        res *= base;
    }
    res
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_math_pow_uint8(base: u8, power: u8) -> u8 {
    if base == 0 && power == 0 {
        panic!("Cannot calculate 0 ** 0.");
    }
    let mut res = 1_u8;
    for _ in 0..power {
        res *= base;
    }
    res
}

#[unsafe(no_mangle)]
unsafe extern "C" fn std_math_pow_int16(base: i16, power: i16) -> i16 {
    if base == 0 && power == 0 {
        panic!("Cannot calculate 0 ** 0.");
    }
    let mut res = 1_i16;
    for _ in 0..power {
        res *= base;
    }
    res
}
