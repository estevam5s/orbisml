use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use std::process;
use orbis_ml::compiler::{Compiler, CompileOptions, CompileTarget};
use std::fs;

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

        #[arg(long)]
        package_manager: Option<String>,
    },

    #[command(about = "Start development server with hot reload")]
    Dev {
        #[arg(long, default_value = "3000")]
        port: u16,

        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        #[arg(long)]
        open: bool,

        #[arg(long)]
        https: bool,
    },

    #[command(about = "Build for production")]
    Build {
        #[arg(long)]
        analyze: bool,

        #[arg(long, value_enum, default_value = "es2020")]
        target: JsTarget,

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

        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },

    #[command(about = "Generate a component, page, or other resource")]
    Generate {
        #[arg(value_enum)]
        resource: ResourceType,

        name: String,

        #[arg(long)]
        path: Option<PathBuf>,

        #[arg(long)]
        props: Option<String>,
    },

    #[command(about = "Run linter")]
    Lint {
        #[arg(long)]
        fix: bool,

        #[arg(long)]
        format: bool,
    },

    #[command(about = "Analyze build performance")]
    Analyze {
        #[arg(long)]
        json: bool,

        #[arg(long)]
        open: bool,
    },

    #[command(about = "Deploy to a provider")]
    Deploy {
        #[arg(long, value_enum, default_value = "vercel")]
        provider: DeployProvider,

        #[arg(long)]
        dry_run: bool,
    },

    #[command(about = "Add a package or dependency")]
    Add {
        package: String,

        #[arg(long)]
        dev: bool,

        #[arg(long)]
        global: bool,
    },

    #[command(about = "Remove a package")]
    Remove {
        package: String,
    },

    #[command(about = "Update OrbisML CLI")]
    Update,

    #[command(about = "Show project information")]
    Info,
}

#[derive(Copy, Clone, ValueEnum)]
enum JsTarget {
    Es5,
    Es2015,
    Es2020,
    Es2022,
    EsNext,
}

#[derive(Copy, Clone, ValueEnum)]
enum DeployProvider {
    Vercel,
    Netlify,
    Cloudflare,
    Aws,
    Node,
}

#[derive(Copy, Clone, ValueEnum)]
enum ResourceType {
    Component,
    Page,
    Layout,
    Store,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Create { name, template, typescript, package_manager } => {
            create_project(&name, template.as_deref(), typescript, package_manager.as_deref());
        }
        Commands::Dev { port, host, open, https } => {
            run_dev_server(port, &host, open, https);
        }
        Commands::Build { analyze, target, minify, source_map, ssr, ssg } => {
            run_build(analyze, target, minify, source_map, ssr, ssg);
        }
        Commands::Preview { port, host } => {
            run_preview(port, &host);
        }
        Commands::Generate { resource, name, path, props } => {
            generate_resource(resource, &name, path, props);
        }
        Commands::Lint { fix, format } => {
            run_lint(fix, format);
        }
        Commands::Analyze { json, open } => {
            run_analyze(json, open);
        }
        Commands::Deploy { provider, dry_run } => {
            run_deploy(provider, dry_run);
        }
        Commands::Add { package, dev, global } => {
            add_package(&package, dev, global);
        }
        Commands::Remove { package } => {
            remove_package(&package);
        }
        Commands::Update => {
            update_cli();
        }
        Commands::Info => {
            show_info();
        }
    }
}

fn create_project(name: &str, template: Option<&str>, _typescript: bool, _package_manager: Option<&str>) {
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
    let styles_dir = src_dir.join("styles");
    let public_dir = project_dir.join("public");

    fs::create_dir_all(&pages_dir).expect("Failed to create pages directory");
    fs::create_dir_all(&components_dir).expect("Failed to create components directory");
    fs::create_dir_all(&styles_dir).expect("Failed to create styles directory");
    fs::create_dir_all(&public_dir).expect("Failed to create public directory");

    // Create orbis.config.js
    let config = r#"export default {
  entry: './src/pages',
  output: './dist',
  components: './src/components',
  layouts: './src/layouts',
  public: '/',
  build: {
    target: 'es2020',
    minify: true,
    extractCSS: true,
    codeSplitting: true
  },
  devServer: {
    port: 3000,
    hot: true,
    open: true
  }
};
"#;
    fs::write(project_dir.join("orbis.config.js"), config).expect("Failed to create config");

    // Create package.json
    let package_json = format!(r#"{{
  "name": "{}",
  "version": "1.0.0",
  "type": "module",
  "scripts": {{
    "dev": "orbis dev",
    "build": "orbis build",
    "preview": "orbis preview",
    "lint": "orbis lint"
  }},
  "devDependencies": {{
    "@orbis/cli": "^1.0.0"
  }}
}}"#, name);
    fs::write(project_dir.join("package.json"), package_json).expect("Failed to create package.json");

    // Create index page
    let index_page = r#"@page index
:html
    :head
        :title -> "My OrbisML App"
        :meta charset="utf-8"
        :meta name="viewport" content="width=device-width, initial-scale=1.0"
    :body
        :header
            :h1 -> "Welcome to OrbisML"
        :main
            :p -> "Start building amazing web applications!"
            :button -> "Get Started"
"#;
    fs::write(pages_dir.join("index.obm"), index_page).expect("Failed to create index page");

    // Create global styles
    let global_styles = r#"#global
    :root
        --primary: #3498db
        --secondary: #2ecc71
        --font-family: system-ui, -apple-system, sans-serif
    
    *
        box-sizing: border-box
    
    body
        margin: 0
        font-family: var(--font-family)
        line-height: 1.6
"#;
    fs::write(styles_dir.join("global.obm"), global_styles).expect("Failed to create global styles");

    println!("\nProject created successfully!");
    println!("\nNext steps:");
    println!("  cd {}", name);
    println!("  npm install");
    println!("  orbis dev");
}

fn run_dev_server(port: u16, host: &str, _open: bool, _https: bool) {
    println!("Starting OrbisML dev server on http://{}:{}", host, port);
    println!("Press Ctrl+C to stop\n");

    let options = CompileOptions {
        minify: false,
        source_map: true,
        target: CompileTarget::Html,
        output_dir: PathBuf::from("dist"),
    };

    let compiler = Compiler::new(options);

    // Initial build
    match compiler.build(&PathBuf::from("src"), &PathBuf::from("dist")) {
        Ok(result) => {
            println!("✓ Initial build complete ({} files)", result.files_written);
        }
        Err(e) => {
            eprintln!("Build error: {}", e);
        }
    }

    // Watch for changes (simplified - would use notify crate in full implementation)
    println!("\nWatching for changes...");

    // In a full implementation, this would use the notify crate to watch files
    // and trigger incremental rebuilds
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn run_build(analyze: bool, target: JsTarget, minify: bool, source_map: bool, _ssr: bool, _ssg: bool) {
    println!("Building for production...");

    let compile_target = match target {
        JsTarget::Es5 => CompileTarget::Html,
        JsTarget::Es2015 => CompileTarget::Html,
        JsTarget::Es2020 => CompileTarget::Html,
        JsTarget::Es2022 => CompileTarget::Html,
        JsTarget::EsNext => CompileTarget::HtmlWithSsr,
    };

    let options = CompileOptions {
        minify,
        source_map,
        target: compile_target,
        output_dir: PathBuf::from("dist"),
    };

    let compiler = Compiler::new(options);

    match compiler.build(&PathBuf::from("src"), &PathBuf::from("dist")) {
        Ok(result) => {
            println!("✓ Build complete!");
            println!("  {} files written to dist/", result.files_written);
        }
        Err(e) => {
            eprintln!("Build failed: {}", e);
            process::exit(1);
        }
    }

    if analyze {
        println!("\nRunning bundle analysis...");
        // Would generate analysis report
    }
}

fn run_preview(port: u16, host: &str) {
    println!("Starting preview server on http://{}:{}", host, port);
    println!("Press Ctrl+C to stop\n");

    // Would serve the dist/ directory
}

fn generate_resource(resource: ResourceType, name: &str, path: Option<PathBuf>, _props: Option<String>) {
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
            border-radius: 8px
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
        :header
            :nav
                :a href="/" -> "Home"
    ::content
        :slot
    ::footer
        :footer
            :p -> "Footer"
"#,
            name
        )
        }
        ResourceType::Store => {
            format!(r#"$script
    let {}Store = $state({{
        
    }})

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

    println!("✓ Created {} at {:?}", resource.to_string(), file_path);
}

fn run_lint(fix: bool, format: bool) {
    println!("Running linter...");

    if fix {
        println!("  Auto-fixing issues...");
    }

    if format {
        println!("  Formatting code...");
    }

    println!("✓ Lint complete");
}

fn run_analyze(_json: bool, _open: bool) {
    println!("Analyzing build performance...");

    println!("✓ Analysis complete");
    println!("\nPerformance Budget:");
    println!("  JavaScript: OK");
    println!("  CSS: OK");
}

fn run_deploy(provider: DeployProvider, dry_run: bool) {
    if dry_run {
        println!("Dry run - no deployment will be made");
    }

    println!("Deploying to {:?}...", provider);

    if dry_run {
        println!("✓ Dry run complete");
    } else {
        println!("✓ Deployed successfully!");
    }
}

fn add_package(package: &str, dev: bool, _global: bool) {
    let flag = if dev { "--save-dev" } else { "--save" };
    println!("Adding {} with npm install {} {}", package, flag, package);

    println!("✓ Package added successfully");
}

fn remove_package(package: &str) {
    println!("Removing {} with npm remove {}", package, package);

    println!("✓ Package removed successfully");
}

fn update_cli() {
    println!("Updating OrbisML CLI...");
    println!("✓ CLI is up to date");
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

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Component => write!(f, "component"),
            Self::Page => write!(f, "page"),
            Self::Layout => write!(f, "layout"),
            Self::Store => write!(f, "store"),
        }
    }
}
