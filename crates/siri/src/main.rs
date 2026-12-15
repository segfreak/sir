use std::{ffi::CString, fs::File, io::BufWriter, path::PathBuf, str::FromStr};

use clap::Parser;
use fear::prelude::OptLevel;
use fear_compiler_api::{Backend, jit};
use sir_text::{lexer, parser};
use target_lexicon::Triple;

#[derive(Debug, Parser)]
#[command(name = "siri", version, about = "SIR interpreter")]
struct Cli {
    #[arg(help = "Input module")]
    input: PathBuf,

    #[arg(long = "opt", value_enum)]
    opt_level: Option<OptLevel>,

    #[arg(short, long, value_enum, default_value = "main")]
    entry: String,

    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,

    #[arg(
        short = 'l',
        long = "lib",
        help = "Preload shared libraries",
        num_args = 1..
    )]
    libs: Vec<PathBuf>,

    #[arg(long, help = "Prefer LLVM codegen if enabled")]
    prefer_llvm: bool,
}

fn main() -> anyhow::Result<()> {
    let _ = pretty_env_logger::try_init();

    let cli = Cli::parse();

    let mut libraries = Vec::new();

    for path in &cli.libs {
        log::debug!("loading library: {}", path.display());

        let library = unsafe { libloading::Library::new(path)? };

        libraries.push(library);
    }

    let target_triple = Triple::host();
    let opt_level = cli.opt_level.unwrap_or(OptLevel::Default);

    log::debug!("input:  {}", cli.input.display());
    log::debug!("opt:    {:?}", opt_level);
    log::debug!("target: {}", target_triple);

    let source = std::fs::read_to_string(&cli.input)?;

    let tokens = lexer::Lexer::new(&source)
        .tokenize()
        .map_err(|e| anyhow::anyhow!("lexing failed: {e}"))?;

    let module_name = cli
        .input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("module");

    let module = parser::Parser::new(tokens)
        .parse_module(module_name)
        .map_err(|e| anyhow::anyhow!("parsing failed: {e}"))?;

    let mut fear_module = sir_codegen_fear::lower_module(&module);
    fear_module.optimize(opt_level, &target_triple);

    let config = jit::JitConfig {
        opt_level,
        pic: false,
        triple: target_triple,
        backend: Backend::new_for_jit().expect("failed to select jit codegen-backend"),
    };
    let mut session = jit::JitSession::new(config).expect("failed to create jit session");

    for lib in cli.libs.iter() {
        let _ = session.load_entire_library(lib);
    }

    session.module(&fear_module).expect("jit error");
    session.finalize().expect("jit error");

    type MainFn = unsafe extern "C" fn(i32, *const *const i8) -> i32;
    let main: MainFn = unsafe { session.symbol(&cli.entry).expect("no entry-point") };

    let mut args: Vec<CString> = Vec::with_capacity(cli.args.len() + 1);
    args.push(CString::new(cli.input.to_string_lossy().to_string())?);

    for arg in &cli.args {
        args.push(CString::new(arg.as_str())?);
    }

    let argc = args.len() as i32;

    let mut argv: Vec<*const i8> = args.iter().map(|arg| arg.as_ptr()).collect();
    argv.push(std::ptr::null());

    let exit_code = unsafe { main(argc, argv.as_ptr()) };

    std::process::exit(exit_code)
}
