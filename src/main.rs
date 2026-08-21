use std::env;
use std::process::ExitCode;

use intrinsicgen::ir::Intrinsic;
use intrinsicgen::{parse_arm_ir, parse_riscv_ir, parse_xml_ir};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut path = None;
    let mut limit = 3;
    let mut name = None;
    let mut target = "x86".to_owned();
    let mut emit_header = false;
    let mut header_filter = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--limit" | "-n" => {
                limit = args.next().ok_or("--limit requires a number")?.parse()?;
            }
            "--name" => {
                name = Some(args.next().ok_or("--name requires an intrinsic name")?);
            }
            "--target" | "-t" => {
                target = args.next().ok_or("--target requires x86, arm, or riscv")?;
            }
            "--header" | "--c-header" | "-H" => {
                emit_header = true;
            }
            "--header-filter" | "--header-name" => {
                header_filter = Some(
                    args.next()
                        .ok_or("--header-filter requires a header name")?,
                );
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            _ if !arg.starts_with('-') => path = Some(arg),
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }

    let default_path = match target.as_str() {
        "x86" => "data/x86-intel.xml".to_owned(),
        "arm" => "data/arm_intrinsics.json".to_owned(),
        "riscv" | "riscv-vector" | "rvv" => "data/riscv_vector.json".to_owned(),
        _ => return Err(format!("unsupported target: {target}").into()),
    };
    let path = path.unwrap_or(default_path);

    let ir = match target.as_str() {
        "x86" => parse_xml_ir(&path)?,
        "arm" => parse_arm_ir(&path)?,
        "riscv" | "riscv-vector" | "rvv" => parse_riscv_ir(&path)?,
        _ => return Err(format!("unsupported target: {target}").into()),
    };

    if emit_header {
        let header_output = ir.generate_c_header(header_filter.as_deref());
        print!("{header_output}");
        return Ok(());
    }

    if target == "x86" {
        println!(
            "loaded {} intrinsics from {} (XML version {}, date {})",
            ir.intrinsics.len(),
            path,
            ir.version,
            ir.date
        );
    } else {
        println!(
            "loaded {} intrinsics from {} (target {})",
            ir.intrinsics.len(),
            path,
            ir.target
        );
    }

    let selected: Box<dyn Iterator<Item = &Intrinsic>> = if let Some(name) = name {
        match ir
            .intrinsics
            .iter()
            .find(|intrinsic| intrinsic.name == name)
        {
            Some(intrinsic) => Box::new(std::iter::once(intrinsic)),
            None => return Err(format!("intrinsic `{name}` not found").into()),
        }
    } else {
        Box::new(ir.intrinsics.iter().take(limit))
    };

    for intrinsic in selected {
        println!("\n{intrinsic}");
    }

    Ok(())
}

fn print_help() {
    println!(
        "intrinsicgen\n\
         \n\
         Parse x86 XML, ARM JSON, or RISC-V JSON intrinsics and print the structured IR or C headers.\n\
         \n\
         USAGE:\n\
             intrinsicgen [OPTIONS] [FILE]\n\
         \n\
         OPTIONS:\n\
             -t, --target TARGET       x86, arm, or riscv (default: x86)\n\
             -n, --limit N             print the first N intrinsics (default: 3)\n\
                 --name NAME           print only the named intrinsic\n\
             -H, --header, --c-header  generate and print the C header declarations\n\
                 --header-filter NAME  filter generated header by header name (e.g. riscv_vector.h)\n\
             -h, --help                print this help"
    );
}
