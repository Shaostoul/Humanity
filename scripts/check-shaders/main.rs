//! Every WGSL file named, read as the game reads it: parsed, validated, its switches filled in both ways and validated once more, which wgpu does
//! only when a pipeline is made (src/renderer/shader_loader.rs, `check_switches_filled_in`). One line for each file: `ok <file>`, or
//! `bad <file>`, a tab, the line in it, a tab and what is wrong. scripts/check-shaders.js puts the files together and reads the answers.

use naga::back::{pipeline_constants::process_overrides, PipelineConstants};
use naga::valid::{Capabilities, ValidationFlags, Validator};

fn read(text: &str) -> Result<(), (u32, String)> {
    let said = |line: Option<naga::SourceLocation>, what: String| (line.map_or(0, |l| l.line_number), what.replace(['\n', '\t'], " "));
    let module = naga::front::wgsl::parse_str(text).map_err(|e| said(e.location(text), e.message().to_owned()))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module).map_err(|e| {
        let why = std::iter::successors(std::error::Error::source(&e), |x| x.source()).fold(e.to_string(), |all, x| format!("{all}: {x}"));
        said(e.location(text), why)
    })?;
    if module.entry_points.is_empty() {
        return Err((0, "no entry point: it is a piece of another shader".into()));
    }
    let off: PipelineConstants = module
        .overrides
        .iter()
        .filter(|(_, o)| matches!(module.types[o.ty].inner, naga::TypeInner::Scalar(naga::Scalar::BOOL)))
        .filter_map(|(_, o)| Some((o.name.clone()?, 0.0)))
        .collect();
    for (how, constants) in [("on", PipelineConstants::default()), ("off", off)] {
        for e in &module.entry_points {
            process_overrides(&module, &info, Some((e.stage, e.name.as_str())), &constants)
                .map_err(|x| said(None, format!("{} with its switches {how}: {x:?}", e.name)))?;
        }
    }
    Ok(())
}

fn main() {
    for file in std::env::args().skip(1) {
        match read(&std::fs::read_to_string(&file).expect("a shader file reads")) {
            Ok(()) => println!("ok\t{file}"),
            Err((line, what)) => println!("bad\t{file}\t{line}\t{what}"),
        }
    }
}
