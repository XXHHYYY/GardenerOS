use std::{fs::{self, File}, io::{Result, Write}, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=../user/src");
    println!("cargo:rerun-if-changed=src/linker.ld");
    generate().expect("Failed to generate link_app.S");
}
fn generate() -> Result<()> {
    let mut apps = Vec::new();
    for entry in fs::read_dir("../user/src/bin")? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            apps.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    apps.sort();
    assert!(!apps.is_empty() && apps.len() <= 16);
    let mut file = File::create("src/link_app.S")?;
    writeln!(file, ".section .data\n.align 3\n.global _num_app\n_num_app:\n.quad {}", apps.len())?;
    for i in 0..apps.len() { writeln!(file, ".quad app_{}_start", i)?; }
    writeln!(file, ".quad app_{}_end", apps.len() - 1)?;
    for (i, app) in apps.iter().enumerate() {
        let elf = format!("../user/target/riscv64gc-unknown-none-elf/release/{}", app);
        assert!(Path::new(&elf).is_file(), "Build user applications first");
        println!("cargo:rerun-if-changed={}", elf);
        println!("cargo:warning=app_{}: {}", i, app);
        writeln!(file,
            ".section .data\n.align 3\n.global app_{0}_start\n.global app_{0}_end\napp_{0}_start:\n.incbin \"{1}\"\napp_{0}_end:",
            i, elf)?;
    }
    Ok(())
}
