pub fn parse_bitmap_8x8(lines: [&str; 8]) -> [u8; 8] {
    let mut arr_bytes: [u8; 8] = [0; 8];
    
    for (i, line) in lines.iter().enumerate() {
        for (j, ch) in line.chars().rev().enumerate() {
            if ch == '#' {
                arr_bytes[i] |= 1 << j;
            }
        }
    }
    arr_bytes
}

pub fn render_bitmap_8x8(bytes: [u8; 8]) -> [String; 8] {
    let mut image: [String; 8] = [
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    ];

    for (i, byte) in bytes.iter().enumerate() {
        for bit in (0..u8::BITS).rev() {
            if byte & (1 << bit) != 0 {
                image[i].push('#');
            } else {
                image[i].push('.');
            }
        }
    }
    image
}

pub fn invert_bitmap_8x8(bytes: [u8; 8]) -> [u8; 8] {
    let mut inverted_bytes: [u8; 8] = [0; 8];

    for (i, byte) in bytes.iter().enumerate() {
        inverted_bytes[i] = !byte;
    }
    inverted_bytes
}


fn main() {
    let image = [
        "..####..",
        ".#....#.",
        "#.#..#.#",
        "#..##..#",
        "#......#",
        "#.#..#.#",
        ".#....#.",
        "..####..",
    ];

    let bytes = parse_bitmap_8x8(image);
    println!("Bytes:");
    
    for byte in bytes {
        println!("{byte:08b} 0x{byte:02X}");
    }

    println!();
    println!("Rendered:");

    for line in render_bitmap_8x8(bytes) {
        println!("{line}");
    }

    println!();
    println!("Inverted:");
    
    for line in render_bitmap_8x8(invert_bitmap_8x8(bytes)) {
        println!("{line}");
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_bitmap_8x8() {
        let input = [
            "#.......", 
            ".......#",
            "........",
            "........",
            "........",
            "........",
            "........",
            "........",
        ];

        let expected: [u8; 8] = [
            0b1000_0000,
            0b0000_0001,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
        ];

        assert_eq!(parse_bitmap_8x8(input), expected);
    }

    #[test]
    fn test_render_bitmap_8x8() {
        let input: [u8; 8] = [
            0b1000_0000,
            0b0000_0001,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
        ];
        let expected = [
            "#.......", 
            ".......#",
            "........",
            "........",
            "........",
            "........",
            "........",
            "........",
        ];
        assert_eq!(render_bitmap_8x8(input), expected);
    }

    #[test]
    fn test_invert_bitmap_8x8() {
        let input: [u8; 8] = [
            0b1000_0000,
            0b0000_0001,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
            0b0000_0000,
        ];
        let expected: [u8; 8] = [
            0b0111_1111,
            0b1111_1110,
            0b1111_1111,
            0b1111_1111,
            0b1111_1111,
            0b1111_1111,
            0b1111_1111,
            0b1111_1111,
        ];
        assert_eq!(invert_bitmap_8x8(input), expected);
    }
}