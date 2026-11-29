//! Column filter predicate evaluator (`eq`, `neq`, `contains`, `gt`, `between`, `regex`, nulls).

use super::{CellValue, FilterCondition};
use regex::Regex;
use std::cmp::Ordering;

pub(crate) fn eval_condition(cell: &CellValue, cond: &FilterCondition, re_opt: Option<&Regex>) -> bool {
    match cond.operator.as_str() {
        "is_null" => return cell.is_null(),
        "is_not_null" => return !cell.is_null(),
        _ if cell.is_null() => return false,
        _ => {}
    }
    let cell_str = cell.to_display_string();
    let cell_lower = cell_str.to_lowercase();
    let target = cond.value.trim();
    let target_lower = target.to_lowercase();

    match cond.operator.as_str() {
        "eq" => match (cell.as_f64(), target.replace(',', "").parse::<f64>()) {
            (Some(a), Ok(b)) => (a - b).abs() < 1e-9,
            _ => cell_lower == target_lower,
        },
        "neq" => match (cell.as_f64(), target.replace(',', "").parse::<f64>()) {
            (Some(a), Ok(b)) => (a - b).abs() >= 1e-9,
            _ => cell_lower != target_lower,
        },
        "contains" => cell_lower.contains(&target_lower),
        "not_contains" => !cell_lower.contains(&target_lower),
        "starts_with" => cell_lower.starts_with(&target_lower),
        "ends_with" => cell_lower.ends_with(&target_lower),
        "gt" => cmp_num_or_str(cell, target) == Some(Ordering::Greater),
        "gte" => matches!(cmp_num_or_str(cell, target), Some(Ordering::Greater | Ordering::Equal)),
        "lt" => cmp_num_or_str(cell, target) == Some(Ordering::Less),
        "lte" => matches!(cmp_num_or_str(cell, target), Some(Ordering::Less | Ordering::Equal)),
        "between" => {
            let v2 = cond.value2.as_deref().unwrap_or("").trim();
            match (cell.as_f64(), target.replace(',', "").parse::<f64>(), v2.replace(',', "").parse::<f64>()) {
                (Some(a), Ok(lo), Ok(hi)) => a >= lo && a <= hi,
                _ => cell_lower >= target_lower && cell_lower <= v2.to_lowercase(),
            }
        }
        "regex" => re_opt.map(|re| re.is_match(&cell_str)).unwrap_or(false),
        _ => true,
    }
}

fn cmp_num_or_str(cell: &CellValue, target: &str) -> Option<Ordering> {
    match (cell.as_f64(), target.replace(',', "").parse::<f64>()) {
        (Some(a), Ok(b)) => a.partial_cmp(&b),
        _ => Some(cell.to_display_string().to_lowercase().cmp(&target.to_lowercase())),
    }
}
