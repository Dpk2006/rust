fn main() {
    println!("=== Rust Data Types Demo ===\n");
    
    // Integer Types
    println!("📊 INTEGER TYPES:");
    let i8_val: i8 = -128;
    let i16_val: i16 = 32767;
    let i32_val: i32 = 2_147_483_647;
    let i64_val: i64 = 9_223_372_036_854_775_807;
    
    let u8_val: u8 = 255;
    let u16_val: u16 = 65535;
    let u32_val: u32 = 4_294_967_295;
    
    println!("i8: {}, i16: {}, i32: {}", i8_val, i16_val, i32_val);
    println!("u8: {}, u16: {}, u32: {}", u8_val, u16_val, u32_val);
    println!("i64: {}", i64_val);
    
    // Integer Literals
    println!("\n📝 INTEGER LITERALS:");
    let decimal = 98_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A';
    
    println!("Decimal: {}", decimal);
    println!("Hex 0xff: {}", hex);
    println!("Octal 0o77: {}", octal);
    println!("Binary 0b1111_0000: {}", binary);
    println!("Byte b'A': {}", byte);
    
    // Float Types
    println!("\n🎯 FLOATING-POINT TYPES:");
    let f32_val: f32 = 3.14159;
    let f64_val: f64 = 3.14159265359;
    
    println!("f32: {}", f32_val);
    println!("f64: {}", f64_val);
    println!("f64 (2 decimals): {:.2}", f64_val);
    println!("f64 (6 decimals): {:.6}", f64_val);
    
    // Boolean
    println!("\n✓ BOOLEAN TYPE:");
    let is_rust_awesome: bool = true;
    let is_hard = false;
    println!("Rust awesome? {}", is_rust_awesome);
    println!("Rust hard? {}", is_hard);
    
    // Character
    println!("\n🔤 CHARACTER TYPE:");
    let letter: char = 'R';
    let emoji: char = '🦀';
    let zh_char: char = '中';
    println!("Letter: {}, Emoji: {}, Chinese: {}", letter, emoji, zh_char);
    
    // Type Limits
    println!("\n📏 TYPE LIMITS:");
    println!("u8: {} to {}", u8::MIN, u8::MAX);
    println!("i8: {} to {}", i8::MIN, i8::MAX);
    println!("u32: {} to {}", u32::MIN, u32::MAX);
    println!("i32: {} to {}", i32::MIN, i32::MAX);
    
    // Number Bases
    println!("\n🔢 NUMBER IN DIFFERENT BASES:");
    let num = 42;
    println!("Decimal: {}", num);
    println!("Binary: {:b}", num);
    println!("Hex (lowercase): {:x}", num);
    println!("Hex (uppercase): {:X}", num);
    println!("Octal: {:o}", num);
    
    // Formatting
    println!("\n🎨 FORMATTING:");
    let value = 5;
    println!("Right-aligned (width 5): '{:5}'", value);
    println!("Left-aligned (width 5): '{:<5}'", value);
    println!("Center-aligned (width 5): '{:^5}'", value);
    println!("Zero-padded: '{:05}'", value);
    
    // Type Sizes
    use std::mem;
    println!("\n📦 TYPE SIZES:");
    println!("i8: {} byte", mem::size_of::<i8>());
    println!("i32: {} bytes", mem::size_of::<i32>());
    println!("i64: {} bytes", mem::size_of::<i64>());
    println!("f32: {} bytes", mem::size_of::<f32>());
    println!("f64: {} bytes", mem::size_of::<f64>());
    println!("bool: {} byte", mem::size_of::<bool>());
    println!("char: {} bytes", mem::size_of::<char>());
    
    println!("\n✅ Complete! Check the lesson for more details.");
}
