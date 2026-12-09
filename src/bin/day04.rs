use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_contents: String = fs::read_to_string("inputs/day04.txt")?;

    let instruction_count: u32 = calculate_barcode_instructions(&file_contents);
    println!("Instruction Count: {instruction_count}");

    let long_barcode: &str = &file_contents.lines().collect::<String>();
    let long_barcode_count: u32 = repair_barcode(long_barcode);
    println!("Long Barcode Instruction Count: {long_barcode_count}");

    Ok(())
}

fn calculate_barcode_instructions(all_barcodes: &str) -> u32 {
    let mut counter: u32 = 0;

    for current_barcode in all_barcodes.lines() {
        counter += repair_barcode(current_barcode)
    }

    counter
}

fn handle_question_marks(
    pattern_string: &[char],
    barcode_chars: &[char],
    pattern_length: usize,
) -> Vec<char> {
    let mut new_pattern_string: Vec<char> = Vec::new();

    for (i, current_char) in pattern_string.iter().enumerate() {
        if *current_char != '?' {
            new_pattern_string.push(*current_char);
        } else {
            let mut slot_index: usize = i + pattern_length;
            let mut fill = '?';
            while slot_index < barcode_chars.len() {
                if barcode_chars[slot_index] != '?' {
                    fill = barcode_chars[slot_index];
                }
                slot_index += pattern_length;
            }
            new_pattern_string.push(fill);
        }
    }

    new_pattern_string
}

fn repair_barcode(barcode: &str) -> u32 {
    let chars: Vec<char> = barcode.chars().collect();

    for current_length in 1..=chars.len() {
        let mut pattern_string: Vec<char> = chars[..current_length].to_vec();

        pattern_string = handle_question_marks(&pattern_string, &chars, current_length);

        let fits = chars
            .iter()
            .zip(pattern_string.iter().cycle())
            .all(|(b, p)| *b == '?' || b == p);

        if fits {
            return current_length as u32;
        }
    }

    chars.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_barcode_instructions() {
        let test_barcodes = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let result = calculate_barcode_instructions(&test_barcodes);
        assert_eq!(result, 16);
    }

    #[test]
    fn test_repair_barcode() {
        assert_eq!(repair_barcode(&"rgbrgbrgbr"), 3);
        assert_eq!(repair_barcode(&"?rv"), 2);
        assert_eq!(repair_barcode(&"o??v???y"), 5);
        assert_eq!(repair_barcode(&"??bg?v??"), 4);
        assert_eq!(repair_barcode(&"??b?????"), 1);
        assert_eq!(repair_barcode(&"???"), 1);
    }

    #[test]
    fn test_repair_barcode_edge_cases() {
        assert_eq!(repair_barcode("r?g"), 3);
        assert_eq!(repair_barcode("rgby"), 4);
        assert_eq!(repair_barcode("r"), 1);
    }
    #[test]
    fn test_repair_long_barcode() {
        assert_eq!(
            repair_barcode(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        )
    }
}
