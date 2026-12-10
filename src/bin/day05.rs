use std::collections::HashSet;
use std::fs;

const MAX_DISPLAY_VALUE: u64 = 9999;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_contents: String = fs::read_to_string("inputs/day05.txt")?;

    let operations = build_operations_from_text(&file_contents).ok_or("couldn't parse buttons")?;

    let three_buttons_cook_time: u64 = press_three_buttons_get_total_cook_time(&operations);
    println!("Three Buttons Cook Times Summed: {three_buttons_cook_time}");

    let any_buttons_cook_time: u64 = press_any_buttons_get_total_cook_time(&operations);
    println!("Any Buttons Cook Times Summed: {any_buttons_cook_time}");

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Octal,
    Backspace,
}

fn parse_operation(token: &str) -> Option<Operation> {
    let inner = token.strip_prefix('[')?.strip_suffix(']')?;

    if inner == "oct" {
        return Some(Operation::Octal);
    }
    if inner == "bksp" {
        return Some(Operation::Backspace);
    }
    if let Some(rest) = inner.strip_prefix('*') {
        return Some(Operation::Multiply(rest.parse().ok()?));
    }
    if let Some(rest) = inner.strip_prefix('/') {
        return Some(Operation::Divide(rest.parse().ok()?));
    }
    if let Some((from, to)) = inner.split_once("->") {
        return Some(Operation::Replace {
            from: from.parse().ok()?,
            to: to.parse().ok()?,
        });
    }
    Some(Operation::Append(inner.parse().ok()?))
}

fn build_operations_from_text(input: &str) -> Option<Vec<Operation>> {
    input.split_whitespace().map(parse_operation).collect()
}

fn apply_operation(op: Operation, value: u64) -> Option<u64> {
    match op {
        Operation::Append(n) => format!("{value}{n}").parse().ok(),
        Operation::Multiply(n) => value.checked_mul(n),
        Operation::Divide(n) => value.checked_div(n),
        Operation::Replace { from, to } => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .ok(),
        Operation::Octal => format!("{value:o}").parse().ok(),
        Operation::Backspace => Some(value / 10),
    }
}

fn press_three_buttons_get_total_cook_time(operations: &[Operation]) -> u64 {
    let mut distinct_results: HashSet<u64> = HashSet::new();
    distinct_results.insert(0);

    for &first_op in operations {
        let Some(first_value) = apply_operation(first_op, 0) else {
            continue;
        };
        distinct_results.insert(first_value);

        for &second_op in operations {
            let Some(second_value) = apply_operation(second_op, first_value) else {
                continue;
            };
            distinct_results.insert(second_value);

            for &third_op in operations {
                let Some(third_value) = apply_operation(third_op, second_value) else {
                    continue;
                };
                distinct_results.insert(third_value);
            }
        }
    }

    distinct_results.iter().sum()
}

/// Graph search over screen values: each value is explored once,
/// `seen` stops cycles like 0 → 9 → 0. Vec::pop makes it depth-first;
/// order doesn't matter since we only need what's reachable.
fn press_any_buttons_get_total_cook_time(operations: &[Operation]) -> u64 {
    let mut seen: HashSet<u64> = HashSet::new();
    seen.insert(0);

    let mut to_explore: Vec<u64> = Vec::new();
    to_explore.push(0);

    while let Some(value) = to_explore.pop() {
        for &op in operations {
            let Some(new_value) = apply_operation(op, value) else {
                continue;
            };
            if new_value > MAX_DISPLAY_VALUE {
                continue;
            }
            if seen.insert(new_value) {
                to_explore.push(new_value);
            }
        }
    }

    seen.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_BUTTONS: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_press_three_buttons_get_total_cook_time() {
        assert_eq!(
            press_three_buttons_get_total_cook_time(
                &build_operations_from_text(EXAMPLE_BUTTONS).unwrap()
            ),
            4268
        );
    }

    #[test]
    fn test_press_any_buttons_get_total_cook_time() {
        assert_eq!(
            press_any_buttons_get_total_cook_time(
                &build_operations_from_text(EXAMPLE_BUTTONS).unwrap()
            ),
            35332647
        );

        assert_eq!(
            press_any_buttons_get_total_cook_time(&build_operations_from_text("[9]").unwrap()),
            11106
        );
    }

    #[test]
    fn test_operations() {
        assert_eq!(apply_operation(Operation::Append(9), 9), Some(99));
        assert_eq!(apply_operation(Operation::Multiply(9), 9), Some(81));
        assert_eq!(apply_operation(Operation::Divide(7), 118), Some(16));
        assert_eq!(
            apply_operation(Operation::Replace { from: 9, to: 8 }, 919),
            Some(818)
        );
        assert_eq!(apply_operation(Operation::Octal, 173), Some(255));
        assert_eq!(apply_operation(Operation::Backspace, 999), Some(99));
    }

    #[test]
    fn test_parse_operation() {
        assert_eq!(parse_operation("[9]").unwrap(), Operation::Append(9));
        assert_eq!(parse_operation("[*9]").unwrap(), Operation::Multiply(9));
        assert_eq!(parse_operation("[/9]").unwrap(), Operation::Divide(9));
        assert_eq!(
            parse_operation("[1->9]").unwrap(),
            Operation::Replace { from: 1, to: 9 }
        );
        assert_eq!(parse_operation("[oct]").unwrap(), Operation::Octal);
        assert_eq!(parse_operation("[bksp]").unwrap(), Operation::Backspace);
    }

    #[test]
    fn test_parse_operation_bad_input() {
        assert_eq!(parse_operation("["), None);
        assert_eq!(parse_operation("[abc]"), None);
        assert_eq!(parse_operation("]"), None);
        assert_eq!(parse_operation("abc"), None);
        assert_eq!(parse_operation("[*abc]"), None);
        assert_eq!(parse_operation("[/abc]"), None);
        assert_eq!(parse_operation("[1->abc]"), None);
        assert_eq!(parse_operation("[abc->1]"), None);
        assert_eq!(parse_operation("[2=>1]"), None);
        assert_eq!(parse_operation("[->1]"), None);
        assert_eq!(parse_operation("[]"), None);
        assert_eq!(parse_operation("[-5]"), None);
        assert_eq!(parse_operation("[99999999999999999999]"), None);
    }

    #[test]
    fn test_build_operations_from_text() {
        assert_eq!(
            build_operations_from_text("[9] [*9] [/9]\n"),
            Some(vec![
                Operation::Append(9),
                Operation::Multiply(9),
                Operation::Divide(9)
            ])
        );

        assert_eq!(build_operations_from_text("[9] [zap] [/9]\n"), None);
    }
}
