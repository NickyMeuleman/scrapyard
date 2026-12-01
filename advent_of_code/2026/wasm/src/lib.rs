use aoc_core_wasm::WasmSolution;
use aoc2026::{Answer, Day, Part, solve_part};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn solve(day: u8, part: u8, input: String) -> Result<WasmSolution, JsError> {
    let day = Day::try_new(day)?;
    let part = Part::new(part);

    match solve_part(&day, &part, &input)? {
        Answer::Part(result) => match part {
            Part::One => Ok(WasmSolution {
                part1: Some(result),
                part2: None,
            }),
            Part::Two => Ok(WasmSolution {
                part1: None,
                part2: Some(result),
            }),
            _ => unreachable!(),
        },
        Answer::Both(solution) => Ok(solution.into()),
    }
}
