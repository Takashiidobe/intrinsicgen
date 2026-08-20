# Intrinsicgen
 
Takes x86, ARM, and RISC-V intrinsic definitions and maps them into
a single structured IR to inspect and generate C headers from (and possibly Rust code for Slate).

## Features

- **x86**: Parses Intel XML definitions (`data/x86-intel.xml`)
- **ARM**: Parses ARM JSON definitions (`data/arm_intrinsics.json`)
- **RISC-V**: Parses RISC-V vector and scalar intrinsics and generics (`data/riscv_vector.json`), with an export script (`scripts/export_riscv_ir.py`) hooking into upstream `rvv-intrinsic-generator`
- **Header Generation**: Generates C header declarations and include guards for all architectures

## Usage

```bash
# Print RISC-V intrinsics IR
cargo run -- --target riscv -n 5

# Find a specific RISC-V intrinsic
cargo run -- --target riscv --name __riscv_vadd_vv_i32m1

# Query a generic/overloaded RISC-V intrinsic
cargo run -- --target riscv --name __riscv_vadd

# Generate C header declarations
cargo run -- --target riscv --header --header-filter riscv_vector.h
```

