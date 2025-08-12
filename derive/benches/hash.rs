#![allow(unused)]
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use std::hash::{DefaultHasher, Hash, Hasher};
use bytemuck::{NoUninit, ByteHash};

criterion_group!(benches, bench_compound_struct_64, bench_compound_struct_80, bench_compound_struct_128, bench_compound_struct_160, bench_slice_of_compound_structs, bench_slice_of_u8_newtype, bench_short_slice_of_u8_newtype);
criterion_main!(benches);

fn hash_it(value: impl Hash, mut hasher: impl Hasher) -> u64 {
    // black-box the input and the hasher for accurate measurements.
    // both of these black_box lines make a huge difference on benchmarks!
    black_box(&value);
    black_box(&hasher);
    // actually hash the value
    value.hash(&mut hasher);
    let result = hasher.finish();
    // black-box the output for accurate measurement
    black_box(result);
    result
}

pub fn bench_compound_struct_64(c: &mut Criterion) {
    bench_compound_struct_64_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}

pub fn bench_compound_struct_64_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        Compound64Derive {a: true, b: 10, c: 20, d: 'a'}, "Compound 64-bit struct with [derive(Hash)]", 
        Compound64FastB {a: true, b: 10, c: 20, d: 'a'}, "Compound 64-bit struct with derive_hash_fast_bytemuck", 
        hasher, hasher_name
    );
}

pub fn bench_compound_struct_80(c: &mut Criterion) {
    bench_compound_struct_80_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}


pub fn bench_compound_struct_80_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        Compound80Derive {a: true, b: 2, c: 1337, d: 5, e: 69, f: 0xFFF}, "Compound 80-bit struct with [derive(Hash)]", 
        Compound80FastB {a: true, b: 2, c: 1337, d: 5, e: 69, f: 0xFFF}, "Compound 80-bit struct with derive_hash_fast_bytemuck", 
        hasher, hasher_name
    );
}

pub fn bench_compound_struct_128(c: &mut Criterion) {
    bench_compound_struct_128_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}


pub fn bench_compound_struct_128_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        Compound128Derive {a: 1, b: 2, c: 1337, d: 100500}, "Compound 128-bit struct with [derive(Hash)]", 
        Compound128FastB {a: 1, b: 2, c: 1337, d: 100500}, "Compound 128-bit struct with derive_hash_fast_bytemuck", 
        hasher, hasher_name
    );
}

pub fn bench_compound_struct_160(c: &mut Criterion) {
    bench_compound_struct_160_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}


pub fn bench_compound_struct_160_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        Compound160Derive {a: 1, b: 2, c: 1337, d: 100500, e: 30}, "Compound 160-bit struct with [derive(Hash)]", 
        Compound160FastB {a: 1, b: 2, c: 1337, d: 100500, e: 30}, "Compound 160-bit struct with derive_hash_fast_bytemuck", 
        hasher, hasher_name
    );
}

pub fn bench_slice_of_compound_structs(c: &mut Criterion) {
    bench_slice_of_compound_structs_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}

pub fn bench_slice_of_compound_structs_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        vec![Compound64Derive {a: true, b: 10, c: 20, d: 'a'}; 1024].as_slice(), "Slice of compound 64-bit structs with [derive(Hash)]", 
        vec![Compound64FastB {a: true, b: 10, c: 20, d: 'a'}; 1024].as_slice(), "Slice of compound 64-bit structs with derive_hash_fast_bytemuck", 
        hasher, hasher_name
    );
}

pub fn bench_slice_of_u8_newtype(c: &mut Criterion) {
    bench_slice_of_u8_newtype_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}

pub fn bench_slice_of_u8_newtype_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        vec![U8NewtypeDerive(5); 1024].as_slice(), "Slice of Newtype(u8) with [derive(Hash)], length 1024", 
        vec![U8NewtypeFastB(5); 1024].as_slice(), "Slice of Newtype(u8) with derive_hash_fast_bytemuck, length 1024", 
        hasher, hasher_name
    );
}

pub fn bench_short_slice_of_u8_newtype(c: &mut Criterion) {
    bench_short_slice_of_u8_newtype_with_hasher(c, DefaultHasher::default(), "std::hash::DefaultHasher");
}

pub fn bench_short_slice_of_u8_newtype_with_hasher(c: &mut Criterion, hasher: impl Hasher + Clone, hasher_name: &str) {
    bench_structs_with_hasher(c, 
        vec![U8NewtypeDerive(5); 4].as_slice(), "Slice of Newtype(u8) with [derive(Hash)], length 4", 
        vec![U8NewtypeFastB(5); 4].as_slice(), "Slice of Newtype(u8) with derive_hash_fast_bytemuck, length 4", 
        hasher, hasher_name
    );
}

pub fn bench_structs_with_hasher(c: &mut Criterion, struct_1: impl Hash + Clone, struct_1_name: &str, struct_2: impl Hash + Clone, struct_2_name: &str, mut hasher: impl Hasher + Clone, hasher_name: &str) {
    let mut group = c.benchmark_group(hasher_name);
    group.bench_function(struct_1_name, |b| b.iter(|| hash_it(struct_1.clone(), hasher.clone())));
    group.bench_function(struct_2_name, |b| b.iter(|| hash_it(struct_2.clone(), hasher.clone())));
    group.finish();
}

#[derive(Hash, Clone)]
struct Compound64Derive{
    a: bool,
    b: u8,
    c: u16,
    d: char
}

#[repr(C)]
#[derive(Copy, Clone, NoUninit, ByteHash)]
struct Compound64FastB{
    a: bool,
    b: u8,
    c: u16,
    d: char
}

#[derive(Hash, Clone)]
struct Compound80Derive{
    a: bool,
    b: u8,
    c: u16,
    d: u16,
    e: u16,
    f: u16,
}

#[repr(C)]
#[derive(Copy, Clone, NoUninit, ByteHash)]
struct Compound80FastB{
    a: bool,
    b: u8,
    c: u16,
    d: u16,
    e: u16,
    f: u16,
}

#[derive(Hash, Clone)]
struct Compound128Derive{
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

#[repr(C)]
#[derive(Copy, Clone, NoUninit, ByteHash)]
struct Compound128FastB{
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

#[derive(Hash, Clone)]
struct Compound160Derive{
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
}

#[repr(C)]
#[derive(Copy, Clone, NoUninit, ByteHash)]
struct Compound160FastB{
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
}

#[derive(Clone, Hash)]
struct U8NewtypeDerive(u8);

#[repr(transparent)]
#[derive(Copy, Clone, NoUninit, ByteHash)]
struct U8NewtypeFastB(u8);