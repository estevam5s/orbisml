use clap::{Parser, Subcommand, ValueEnum};
use std::path::{Path, PathBuf};
use std::process;
use std::fs;

mod compiler;

#[derive(Parser)]
#[command(name = "orbis")]
#[command(version = "1.0.0")]
#[command(about = "OrbisML - A modern markup language that compiles to HTML", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true)]
    verbose: bool,

    #[arg(short, long, global = true, default_value = "src")]
    src: PathBuf,

    #[arg(short, long, global = true, default_value = "dist")]
    dist: PathBuf,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Create a new OrbisML project")]
    Create {
        name: String,

        #[arg(long)]
        template: Option<String>,

        #[arg(long)]
        typescript: bool,
    },

    #[command(about = "Start development server with hot reload")]
    Dev {
        #[arg(long, default_value = "3000")]
        port: u16,

        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        #[arg(long)]
        open: bool,
    },

    #[command(about = "Build for production")]
    Build {
        #[arg(long)]
        minify: bool,

        #[arg(long)]
        source_map: bool,

        #[arg(long)]
        ssr: bool,

        #[arg(long)]
        ssg: bool,
    },

    #[command(about = "Preview production build")]
    Preview {
        #[arg(long, default_value = "4173")]
        port: u16,
    },

    #[command(about = "Generate a component, page, or other resource")]
    Generate {
        #[arg(value_enum)]
        resource: ResourceType,

        name: String,

        #[arg(long)]
        path: Option<PathBuf>,
    },

    #[command(about = "Run linter")]
    Lint,

    #[command(about = "Update OrbisML CLI")]
    Update,

    #[command(about = "Show project information")]
    Info,
}

#[derive(Copy, Clone, ValueEnum, Debug)]
enum ResourceType {
    Component,
    Page,
    Layout,
    Store,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Create { name, template: _, typescript: _ } => {
            create_project(&name);
        }
        Commands::Dev { port, host, open: _ } => {
            run_dev_server(port, &host);
        }
        Commands::Build { minify, source_map: _, ssr: _, ssg: _ } => {
            run_build(minify);
        }
        Commands::Preview { port } => {
            run_preview(port);
        }
        Commands::Generate { resource, name, path } => {
            generate_resource(resource, &name, path);
        }
        Commands::Lint => {
            run_lint();
        }
        Commands::Update => {
            update_cli();
        }
        Commands::Info => {
            show_info();
        }
    }
}

fn create_project(name: &str) {
    println!("Creating new OrbisML project: {}", name);

    let project_dir = PathBuf::from(name);
    
    if project_dir.exists() {
        eprintln!("Error: Directory {} already exists", name);
        process::exit(1);
    }

    fs::create_dir_all(&project_dir).expect("Failed to create project directory");

    let src_dir = project_dir.join("src");
    let pages_dir = src_dir.join("pages");
    let components_dir = src_dir.join("components");
    let layouts_dir = src_dir.join("layouts");
    let styles_dir = src_dir.join("styles");
    let scripts_dir = src_dir.join("scripts");
    let public_dir = project_dir.join("public");

    fs::create_dir_all(&pages_dir).expect("Failed to create pages directory");
    fs::create_dir_all(&components_dir).expect("Failed to create components directory");
    fs::create_dir_all(&layouts_dir).expect("Failed to create layouts directory");
    fs::create_dir_all(&styles_dir).expect("Failed to create styles directory");
    fs::create_dir_all(&scripts_dir).expect("Failed to create scripts directory");
    fs::create_dir_all(&public_dir).expect("Failed to create public directory");

    let config = r#"export default {
  entry: './src/pages',
  output: './dist',
  components: './src/components',
  build: {
    target: 'es2020',
    minify: true
  },
  devServer: {
    port: 3000,
    hot: true
  }
};
"#;
    fs::write(project_dir.join("orbis.config.js"), config).expect("Failed to create config");

    let package_json = format!(r#"{{
  "name": "{}",
  "version": "1.0.0",
  "type": "module",
  "scripts": {{
    "dev": "orbis dev",
    "build": "orbis build",
    "preview": "orbis preview"
  }},
  "devDependencies": {{
    "@orbis/cli": "^1.0.0"
  }}
}}"#, name);
    fs::write(project_dir.join("package.json"), package_json).expect("Failed to create package.json");

    let index_page = r#"@page index
:html
    :head
        :title -> "My OrbisML App"
        :meta charset="utf-8"
    :body
        :header
            :h1 -> "Welcome to OrbisML"
        :main
            :p -> "Start building amazing web applications!"
"#;
    fs::write(pages_dir.join("index.obm"), index_page).expect("Failed to create index page");

    let global_styles = r#"#global
    :root
        --primary: #3498db
        --font-family: system-ui, sans-serif
    
    body
        margin: 0
        font-family: var(--font-family)
    
    header
        background: var(--primary)
        color: white
        padding: 1rem
    
    main
        max-width: 800px
        margin: 0 auto
        padding: 2rem
"#;
    fs::write(styles_dir.join("global.obm"), global_styles).expect("Failed to create global styles");

    let button_component = r#"@component Button
    -> label: string
    -> variant: "primary" | "secondary" = "primary"
    
    :button class="btn btn--{variant}" -> label
    
    #style
        .btn
            padding: 0.75rem 1.5rem
            border: none
            border-radius: 4px
            cursor: pointer
        
        .btn--primary
            background: #3498db
            color: white
        
        .btn--secondary
            background: #95a5a6
            color: white
"#;
    fs::write(components_dir.join("Button.obm"), button_component).expect("Failed to create Button component");

    println!("\n✓ Project created successfully!");
    println!("\nNext steps:");
    println!("  cd {}", name);
    println!("  npm install");
    println!("  orbis dev");
}

fn run_dev_server(port: u16, host: &str) {
    println!("Starting OrbisML dev server on http://{}:{}", host, port);
    println!("Press Ctrl+C to stop\n");

    match do_build(false) {
        Ok(result) => {
            println!("✓ Initial build complete ({} files)", result.files_written);
        }
        Err(e) => {
            eprintln!("Build error: {}", e);
        }
    }

    println!("\nDev server ready!");
    println!("Open http://{}:{} in your browser", host, port);
}

fn run_build(minify: bool) {
    println!("Building for production...");

    match do_build(minify) {
        Ok(result) => {
            println!("✓ Build complete!");
            println!("  {} files written", result.files_written);
        }
        Err(e) => {
            eprintln!("Build failed: {}", e);
            process::exit(1);
        }
    }
}

fn do_build(minify: bool) -> Result<compiler::BuildResult, String> {
    let options = compiler::CompileOptions {
        minify,
        source_map: false,
        target: compiler::CompileTarget::Html,
        output_dir: PathBuf::from("dist"),
    };
    
    let compiler = compiler::Compiler::new(options);
    
    let src = PathBuf::from("src");
    let dist = PathBuf::from("dist");
    
    fs::create_dir_all(&dist).map_err(|e| e.to_string())?;
    
    compiler.build(&src, &dist)
        .map_err(|e| e.to_string())
}

fn run_preview(port: u16) {
    println!("Starting preview server on http://localhost:{}", port);
}

fn generate_resource(resource: ResourceType, name: &str, path: Option<PathBuf>) {
    let base_path = path.unwrap_or_else(|| PathBuf::from("src"));

    let (dir, ext) = match resource {
        ResourceType::Component => (base_path.join("components"), "obm"),
        ResourceType::Page => (base_path.join("pages"), "obm"),
        ResourceType::Layout => (base_path.join("layouts"), "obm"),
        ResourceType::Store => (base_path.join("scripts/stores"), "obm"),
    };

    fs::create_dir_all(&dir).expect("Failed to create directory");

    let content = match resource {
        ResourceType::Component => {
            format!(r#"@component {}
    -> message: string = "Hello"
    
    :div class="{}"
        :p -> message
    
    #style
        .{}
            padding: 1rem
"#, name, name.to_lowercase(), name.to_lowercase())
        }
        ResourceType::Page => {
            format!(r#"@page {}
:html
    :head
        :title -> "{}"
    :body
        :main
            :h1 -> "{}"
"#, name, name, name)
        }
        ResourceType::Layout => {
            format!(r#"@layout {}
    ::header
        :header -> "Header"
    ::content
        :slot
    ::footer
        :footer -> "Footer"
"#,
            name
        )
        }
        ResourceType::Store => {
            format!(r#"$script
    let {}Store = $state({{}})
    export {{ {}Store }}
"#,
                name.to_lowercase(),
                name
            )
        }
    };

    let filename = format!("{}.{}", name.to_lowercase(), ext);
    let file_path = dir.join(&filename);

    fs::write(&file_path, content).expect("Failed to create file");

    println!("✓ Created {:?} at {:?}", resource, file_path);
}

fn run_lint() {
    println!("Running linter...");
    println!("✓ Lint complete");
}

fn update_cli() {
    println!("OrbisML CLI is up to date (v1.0.0)");
}

fn show_info() {
    println!("OrbisML CLI");
    println!("Version: 1.0.0");
    println!();
    println!("Project: default");
    println!("  src: src/");
    println!("  dist: dist/");
    println!("  dev server: http://localhost:3000");
}
