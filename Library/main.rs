// SCIA (Secret Intellegence Agency)
// 
//  ██████  ▄████▄   ██▓ ▄▄▄      
//▒██    ▒ ▒██▀ ▀█  ▓██▒▒████▄    
//░ ▓██▄   ▒▓█    ▄ ▒██▒▒██  ▀█▄  
//  ▒   ██▒▒▓▓▄ ▄██▒░██░░██▄▄▄▄██ 
//▒██████▒▒▒ ▓███▀ ░░██░ ▓█   ▓██▒
//▒ ▒▓▒ ▒ ░░ ░▒ ▒  ░░▓   ▒▒   ▓▒█░
//░ ░▒  ░ ░  ░  ▒    ▒ ░  ▒   ▒▒ ░
//░  ░  ░  ░         ▒ ░  ░   ▒   
//      ░  ░ ░       ░        ░  ░
//         ░                      
// ⊹₊˚‧︵‿₊⊱·✶·⊰₊‿︵‧˚₊⊹
// SCIA / Intellegence Division (9033)
// All data, information & files in this repo may be used outside of SCIA/github.
// This is the Official ".github" Repo for the SCIA Agency.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDERS: &[&str] = &[
    "Archives",
    "Assets",
    "audio",
    "Docs",
    "Files",
    "Images",
    "saves",
    "Tools",
    "Trash",
    "Uploads",
    "Video",
];

fn classify(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match extension.as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz"
        | "bz2" | "xz" => "Archives",

        "obj" | "fbx" | "blend" | "stl" | "gltf"
        | "glb" | "rbxm" | "rbxmx" | "dds"
        | "tga" => "Assets",

        "mp3" | "wav" | "ogg" | "flac" | "aac"
        | "m4a" | "opus" | "wma" => "audio",

        "pdf" | "doc" | "docx" | "txt" | "md"
        | "ppt" | "pptx" | "xls" | "xlsx"
        | "odt" | "rtf" | "csv" => "Docs",

        "png" | "jpg" | "jpeg" | "gif" | "svg"
        | "webp" | "bmp" | "ico" | "tiff"
        | "heic" => "Images",

        "sav" | "save" | "bak" => "saves",

        "exe" | "msi" | "bat" | "cmd" | "sh"
        | "appimage" | "deb" | "rpm" => "Tools",

        "mp4" | "mov" | "mkv" | "avi" | "webm"
        | "wmv" | "flv" | "mpeg" => "Video",

        _ => "Files",
    }
}

fn initialize(root: &Path) -> io::Result<()> {
    for folder in FOLDERS {
        fs::create_dir_all(root.join(folder))?;
    }

    Ok(())
}

fn transfer(source: &Path, directory: &Path) -> io::Result<PathBuf> {
    let filename = source.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Invalid filename")
    })?;

    let stem = source.file_stem().unwrap_or(filename);
    let extension = source.extension();

    for index in 0u64.. {
        let destination = if index == 0 {
            directory.join(filename)
        } else {
            let mut name = stem.to_os_string();

            name.push(format!("_{}", index));

            if let Some(ext) = extension {
                name.push(".");
                name.push(ext);
            }

            directory.join(name)
        };

        match fs::hard_link(source, &destination) {
            Ok(()) => {
                fs::remove_file(source)?;
                return Ok(destination);
            }

            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                continue;
            }

            Err(error) => return Err(error),
        }
    }

    unreachable!()
}

fn main() -> io::Result<()> {
    let root = env::current_dir()?;

    if !root.join("Uploads").is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Run this program from the Library directory.",
        ));
    }

    initialize(&root)?;

    let uploads = root.join("Uploads");

    let mut organized = 0;
    let mut skipped = 0;
    let mut failed = 0;

    println!("================================");
    println!("        LIBRARY ORGANIZER");
    println!("================================\n");

    for entry in fs::read_dir(&uploads)? {
        let entry = entry?;
        let source = entry.path();

        if !entry.file_type()?.is_file() {
            skipped += 1;
            continue;
        }

        let filename = entry.file_name();
        let name = filename.to_string_lossy();
        let lowercase = name.to_ascii_lowercase();

        if matches!(
            lowercase.as_str(),
            "readme" | "readme.md" | "readme.txt" | "uploadhere"
        ) {
            skipped += 1;
            continue;
        }

        let category = classify(&source);
        let directory = root.join(category);

        match transfer(&source, &directory) {
            Ok(destination) => {
                println!(
                    "[OK] {} -> {}/{}",
                    name,
                    category,
                    destination.file_name().unwrap().to_string_lossy()
                );

                organized += 1;
            }

            Err(error) => {
                eprintln!("[ERROR] {}: {}", name, error);
                failed += 1;
            }
        }
    }

    println!("\n================================");
    println!("Organized: {}", organized);
    println!("Skipped:   {}", skipped);
    println!("Failed:    {}", failed);
    println!("================================");

    Ok(())
}

// End of thy line
// SCIA (ID)