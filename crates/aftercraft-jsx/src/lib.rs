//! Runs After Effects-style .jsx scripts against an Aftercraft project.
use aftercraft_core::Project;
use boa_engine::{Context, Source};
use serde::Deserialize;

const PRELUDE: &str = include_str!("prelude.js");

#[derive(Debug, Deserialize)]
pub struct ScriptResult {
    pub project: Project,
    pub logs: Vec<String>,
}

pub fn run_script(src: &str) -> Result<ScriptResult, String> {
    let mut ctx = Context::default();
    ctx.eval(Source::from_bytes(PRELUDE))
        .map_err(|e| format!("prelude: {e:?}"))?;
    ctx.eval(Source::from_bytes(src))
        .map_err(|e| format!("{e:?}"))?;
    let out = ctx
        .eval(Source::from_bytes("__export()"))
        .map_err(|e| format!("export: {e:?}"))?;
    let json = out
        .to_string(&mut ctx)
        .map_err(|e| format!("export: {e:?}"))?
        .to_std_string_escaped();
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_script() {
        let r = run_script(include_str!("../../../examples/hello.jsx")).unwrap();
        assert_eq!(r.project.comps.len(), 1);
        assert_eq!(r.project.comps[0].layers.len(), 2);
    }
}
