use std::{fs::File, io::BufWriter, path::PathBuf, str::FromStr};

use clap::*;
use fear::prelude::OptLevel;
use fear_compiler_api::aot;
use sir_text::{lexer, parser};
use target_lexicon::Triple;

#[derive(Debug, Parser)]
#[command(name = "sirc", version, about = "SIR compiler")]
struct Cli {
    #[arg(help = "Input module")]
    input: PathBuf,

    #[arg(short = 'o', long = "output", help = "Output object file")]
    output_path: Option<PathBuf>,

    #[arg(long = "opt", value_enum)]
    opt_level: Option<OptLevel>,

    #[command(flatten)]
    pub emit: EmitFlags,

    #[arg(
        short = 't',
        long = "triple",
        value_parser = |s: &str| {
            Triple::from_str(s).map_err(|e| e.to_string())
        },
        help = "Target platform triple (defaults to host)"
    )]
    target_triple: Option<Triple>,

    #[arg(long = "pic", help = "Enable position-independent code generation")]
    pic: bool,
}

#[derive(Debug, Args)]
#[group(multiple = false)]
pub struct EmitFlags {
    #[arg(short = 'F', long = "emit-fear", help = "Emit fear binary module")]
    pub fear: bool,

    #[arg(short = 'S', long = "emit-asm", help = "Emit assembly")]
    pub asm: bool,
}

fn main() -> anyhow::Result<()> {
    let _ = pretty_env_logger::try_init();

    let cli = Cli::parse();

    let ext = match (cli.emit.fear, cli.emit.asm) {
        (true, false) => "bin",
        (false, true) => "s",
        (false, false) => "o",
        (true, true) => unreachable!(),
    };

    let output = cli
        .output_path
        .unwrap_or_else(|| cli.input.with_extension(ext));

    let target_triple = cli.target_triple.unwrap_or_else(Triple::host);
    let opt_level = cli.opt_level.unwrap_or(OptLevel::Default);

    log::debug!("input:  {}", cli.input.display());
    log::debug!("output: {}", output.display());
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

    let file = File::create(&output)?;
    let writer = BufWriter::new(file);

    if cli.emit.fear {
        fear_binary::write(&fear_module, writer).expect("failed to write binary module");
        return Ok(());
    }

    aot::compile_module(
        &fear_module,
        &aot::CompilerConfig::setup(
            if cli.emit.asm {
                aot::OutputType::Assembly
            } else {
                aot::OutputType::Object
            },
            target_triple,
            opt_level,
            cli.pic,
            None,
        ),
        writer,
    )
    .expect("failed to compile module");

    Ok(())
}
