use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn sanitize_and_restrict_path(input: &str) -> io::Result<PathBuf> {
    let p = Path::new(input);
    if input.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty filename"));
    }
    let canonical = if p.exists() {
        fs::canonicalize(p)?
    } else {
        let cwd = env::current_dir()?;
        cwd.join(p)
    };
    let cwd = env::current_dir()?.canonicalize()?;
    if !canonical.starts_with(&cwd) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Operation outside of current directory is not allowed",
        ));
    }
    Ok(canonical)
}

fn timestamp() -> String {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(dur) => format!("{}", dur.as_secs()),
        Err(_) => "unknown".to_string(),
    }
}

fn log_action(action: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("logfile.txt")?;
    writeln!(file, "[{}] {}", timestamp(), action)?;
    Ok(())
}

fn backup_file(filename: &str) -> io::Result<PathBuf> {
    let src = sanitize_and_restrict_path(filename)?;
    if !src.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "source file does not exist"));
    }
    let bak = src.with_extension("bak");
    fs::copy(&src, &bak)?;
    log_action(&format!("Performed backup: {} -> {}", src.display(), bak.display()))?;
    Ok(bak)
}

fn restore_file(filename: &str) -> io::Result<PathBuf> {
    let dst = sanitize_and_restrict_path(filename)?;
    let bak = dst.with_extension("bak");
    if !bak.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "backup file does not exist"));
    }
    fs::copy(&bak, &dst)?;
    log_action(&format!("Performed restore: {} -> {}", bak.display(), dst.display()))?;
    Ok(dst)
}

fn delete_file(filename: &str, confirm_input: Option<&str>) -> io::Result<()> {
    let target = sanitize_and_restrict_path(filename)?;
    if !target.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "file does not exist"));
    }
    let confirmed = match confirm_input {
        Some(s) => s.eq_ignore_ascii_case("yes"),
        None => {
            println!("Are you sure you want to delete {}? (yes/no):", target.display());
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            input.trim().eq_ignore_ascii_case("yes")
        }
    };
    if confirmed {
        fs::remove_file(&target)?;
        log_action(&format!("Deleted file: {}", target.display()))?;
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::Other, "deletion not confirmed"))
    }
}

fn print_usage(program: &str) {
    eprintln!("Usage: {} <filename> <backup|restore|delete>", program);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        print_usage(&args[0]);
        return;
    }
    let filename = &args[1];
    let command = &args[2].to_lowercase();
    let res = match command.as_str() {
        "backup" => backup_file(filename).map(|p| format!("Backup created: {}", p.display())),
        "restore" => restore_file(filename).map(|p| format!("Restored: {}", p.display())),
        "delete" => delete_file(filename, None).map(|_| "File deleted".to_string()),
        _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown command")),
    };
    match res {
        Ok(msg) => println!("{}", msg),
        Err(e) => eprintln!("Error: {}", e),
    }
}
