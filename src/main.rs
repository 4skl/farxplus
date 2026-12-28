mod cli;
mod far_fmt;
mod gui;

use clap::Parser;
use cli::{Cli, Commands};
use far_fmt::{FarArchive, FileSource};
use std::process;

use gtk4 as gtk;
use gtk::prelude::*;
use gio::ApplicationFlags;

/// Makes bundled GSettings schemas visible to GLib on Windows.
///
/// The Windows release zip ships the compiled schemas in
/// `<exe_dir>\share\glib-2.0\schemas\` (copied from the MSYS2 sysroot by CI).
/// Without this, GTK/GIO cannot find any schemas and aborts the process with
/// `GLib-GIO-ERROR: No GSettings schemas are installed on the system` when a
/// file chooser (or anything else) creates a GSettings object.
///
/// Must be called before any GTK/GIO code runs. No-op on Linux/macOS, where
/// schemas are already available through system data directories.
fn configure_gsettings_schemas() {
    #[cfg(target_os = "windows")]
    {
        let Ok(exe) = std::env::current_exe() else { return; };
        let Some(exe_dir) = exe.parent() else { return; };

        let schema_dir = exe_dir.join("share").join("glib-2.0").join("schemas");
        if !schema_dir.join("gschemas.compiled").is_file() {
            // No bundled schemas (e.g. dev run next to the MSYS2 sysroot);
            // GLib's system defaults apply.
            return;
        }

        let schema_dir_str = schema_dir.to_string_lossy().to_string();
        let share_dir_str = exe_dir.join("share").to_string_lossy().to_string();

        // GSETTINGS_SCHEMA_DIR is a ';' separated list of schema directories on
        // Windows; put ours first so the bundled gschemas.compiled wins.
        // SAFETY: called once at startup, single-threaded, before any GTK/GIO
        // or worker threads exist; required on edition 2024 where set_var is unsafe.
        let existing = std::env::var("GSETTINGS_SCHEMA_DIR").unwrap_or_default();
        let schema_dirs = if existing.is_empty() {
            schema_dir_str
        } else {
            format!("{schema_dir_str};{existing}")
        };
        // SAFETY: see comment above.
        unsafe {
            std::env::set_var("GSETTINGS_SCHEMA_DIR", schema_dirs);
        }

        // Also expose the bundled `share/` tree via XDG_DATA_DIRS so GIO/GTK
        // can resolve other data files (icons, .desktop, mime info, ...) if
        // they are ever bundled alongside the schemas.
        let existing = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
        let data_dirs = if existing.is_empty() {
            share_dir_str
        } else {
            format!("{share_dir_str}:{existing}")
        };
        // SAFETY: see comment above.
        unsafe {
            std::env::set_var("XDG_DATA_DIRS", data_dirs);
        }
    }

    // On Linux/macOS the schemas come from system paths; nothing to do.
}

fn main() -> glib::ExitCode {
    // Set global app name for the OS taskbars, docks, and about dialogs
    gtk::glib::set_application_name("FARxPlus");
    gtk::glib::set_prgname(Some("FARxPlus"));

    // Must happen before any GTK/GIO code touches GSettings (e.g. the native
    // file choosers), otherwise Windows aborts with:
    //   GLib-GIO-ERROR: No GSettings schemas are installed on the system
    configure_gsettings_schemas();

    let cli_args = Cli::parse();

    // Route 1: Command Line Interface
    if let Some(command) = cli_args.command {
        match command {
            Commands::Extract { input, output } => {
                println!("📦 Extracting: {:?} -> {:?}", input, output);
                match FarArchive::open(&input) {
                    Ok(archive) => {
                        if let Err(e) = archive.extract_all(&output) {
                            eprintln!("❌ Extraction failed: {}", e);
                            process::exit(1);
                        }
                        println!("✅ Extraction complete!");
                    }
                    Err(e) => {
                        eprintln!("❌ Failed to open archive: {}", e);
                        process::exit(1);
                    }
                }
            }
            Commands::Pack { input_dir, output } => {
                println!("🗜️ Packing: {:?} -> {:?}", input_dir, output);
                let mut archive = FarArchive::new_empty("CLI_Pack.far".to_string());
                
                let mut dirs_to_visit = vec![(input_dir.clone(), String::new())];
                while let Some((dir, virtual_parent)) = dirs_to_visit.pop() {
                    if let Ok(entries) = std::fs::read_dir(&dir) {
                        for entry in entries.flatten() {
                            let path = entry.path();
                            let name = path.file_name().unwrap().to_string_lossy();
                            let v_path = if virtual_parent.is_empty() { name.to_string() } else { format!("{}/{}", virtual_parent, name) };
                            
                            if path.is_dir() {
                                dirs_to_visit.push((path, v_path));
                            } else {
                                FarArchive::insert_node(&mut archive.tree_root, &v_path, FileSource::OnDisk(path));
                            }
                        }
                    }
                }

                if let Err(e) = archive.save_to_disk(&output) {
                    eprintln!("❌ Packing failed: {}", e);
                    process::exit(1);
                }
                println!("✅ Packing complete!");
            }
            Commands::List { input } => {
                println!("📋 Listing contents of: {:?}", input);
                match FarArchive::open(&input) {
                    Ok(archive) => {
                        let mut stack = vec![(&archive.tree_root, String::new())];
                        let mut count = 0;
                        let mut total_size = 0;

                        while let Some((node, path)) = stack.pop() {
                            if !node.is_dir {
                                let size = node.source.as_ref().map(|s| s.size()).unwrap_or(0);
                                println!("- {} ({} bytes)", path, size);
                                count += 1;
                                total_size += size;
                            }
                            // Process in reverse so they pop off the stack in alphabetical order
                            for (name, child) in node.children.iter().rev() {
                                let child_path = if path.is_empty() { name.clone() } else { format!("{}/{}", path, name) };
                                stack.push((child, child_path));
                            }
                        }
                        println!("-------------------");
                        println!("Total files: {}", count);
                        println!("Total decompressed size: {} bytes", total_size);
                    }
                    Err(e) => {
                        eprintln!("❌ Failed to open archive: {}", e);
                        process::exit(1);
                    }
                }
            }
        }
        return glib::ExitCode::SUCCESS;
    }

    // Route 2: GTK Desktop Application
    let app = gtk::Application::builder()
        .application_id("com.az.farxplus")
        .flags(ApplicationFlags::empty())
        .build();

    app.connect_activate(gui::build_ui);
    
    // Run the app (passing empty args since CLI was already parsed)
    app.run_with_args(&Vec::<String>::new())
}