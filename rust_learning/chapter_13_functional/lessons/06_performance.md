# Lesson 6: Performance - Iterators vs Loops

## 🚀 Zero-Cost Abstractions
Iterators in Rust compile down to the same machine code as hand-written loops!

### Manual Loop
```rust
let buffer: &mut [i32];
let coefficients: [i64; 12];
let qlp_shift: i16;

for i in 12..buffer.len() {
    let prediction = coefficients.iter()
        .zip(&buffer[i - 12..i])
        .map(|(&c, &s)| c * s as i64)
        .sum::<i64>() >> qlp_shift;
    
    let delta = buffer[i];
    buffer[i] = prediction as i32 + delta;
}
```

This compiles to **vectorized assembly** using SIMD instructions - same as if you wrote it by hand!

## 📊 Benchmarking

Real benchmarks from Rust project:
```
test bench_search_for_car            ... bench:  19,620 ns/iter (+/- 434)
test bench_search_for_car_iterator   ... bench:  19,234 ns/iter (+/- 517)
```

**Iterator version is actually faster** in some cases due to compiler optimizations!

## 💡 When to Use What

**Use Iterators:**
- More readable
- Harder to mess up (no off-by-one errors)
- Easier to chain operations
- Same performance

**Use Loops:**
- Very complex control flow
- Need mid-loop breaks with complex logic
- Personal preference (both are fine!)

## 🎯 Best Practice
Start with iterators. If you find yourself fighting the iterator API, use a loop. Both are zero-cost!
