mod files;
mod commands;
mod utils;

use clap::{Parser, Subcommand};
use crate::commands::build::build;
use crate::commands::create_entity::create_entity;
use crate::commands::create_scene::create_scene;
use crate::commands::create_service::create_service;
use crate::commands::init::init_repository;
use crate::commands::release::release;
use crate::commands::run::run;
use crate::utils::{get_current_dir_name, is_valid_identifier};

#[derive(Parser, Debug)]
#[command(name = "artengine", about = "CLI tools for ArtEngine – a lightweight 2D game engine")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize a new project in the given folder
    Init {
        /// Name of the project
        project_name: String,
    },
    /// Add an element (entity, ui, service, scene)
    Add {
        /// Type of element (entity/ui/service/scene)
        kind: String,
        /// Name of the element
        name: String,
    },
    /// Build the project (mvn clean install)
    Build,
    /// Run the project JAR
    Run,
    /// Package project for release
    Release,
}

fn main() {
    let cli = Cli::parse();
    let project_name = get_current_dir_name();

    match cli.command {
        Commands::Init { project_name } => {
            if !is_valid_identifier(&project_name) {
                eprintln!("❌ Error: Project name can only contain alphanumeric characters.");
                std::process::exit(1);
            }
            init_repository(&project_name)

        },
        Commands::Add { kind, name } => {
            if !is_valid_identifier(&name) {
                eprintln!("❌ Error: Project name can only contain alphanumeric characters.");
                std::process::exit(1);
            }
            match kind.as_str() {
                "entity" => create_entity(&project_name, &name, "entities"),
                "ui" => create_entity(&project_name, &name, "ui"),
                "service" => create_service(&project_name, &name),
                "scene" => create_scene(&project_name, &name),
                _ => eprintln!("❌ Error: Invalid type '{}'. Use entity/ui/service.", kind),
            }
        },
        Commands::Build => build(),
        Commands::Run => run(&project_name),
        Commands::Release => release(&project_name),
    }
}



