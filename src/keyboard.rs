const KEYBOARD_DATA_PORT: u16 = 0x60;
const KEYBOARD_STATUS_PORT: u16 = 0x64;

pub struct Keyboard;

impl Keyboard {
    pub fn wait_and_read_scancode() -> u8 {
        unsafe {
            loop {
                let status: u8; // useless mut
                core::arch::asm!(
                    "in al, dx",
                    in("dx") KEYBOARD_STATUS_PORT,
                    out("al") status,
                    options(nomem, nostack)
                );
                if status & 1 != 0 {
                    break;
                }
            }
            
            let value: u8; // useless mut 
            core::arch::asm!(
                "in al, dx",
                in("dx") KEYBOARD_DATA_PORT,
                out("al") value,
                options(nomem, nostack)
            );
            value
        }
    }

    pub fn scancode_to_char(scancode: u8, shift: bool) -> Option<char> {

        // ignore key release events ps/2 set 1
        if scancode & 0x80 != 0 {
            return None;
        }
        let (normal, shifted) = match scancode {
            0x1E => ('a', 'A'),
            0x30 => ('b', 'B'),
            0x2E => ('c', 'C'),
            0x20 => ('d', 'D'),
            0x12 => ('e', 'E'),
            0x21 => ('f', 'F'),
            0x22 => ('g', 'G'),
            0x23 => ('h', 'H'),
            0x17 => ('i', 'I'),
            0x24 => ('j', 'J'),
            0x25 => ('k', 'K'),
            0x26 => ('l', 'L'),
            0x32 => ('m', 'M'),
            0x31 => ('n', 'N'),
            0x18 => ('o', 'O'),
            0x19 => ('p', 'P'),
            0x10 => ('q', 'Q'),
            0x13 => ('r', 'R'),
            0x1F => ('s', 'S'),
            0x14 => ('t', 'T'),
            0x16 => ('u', 'U'),
            0x2F => ('v', 'V'),
            0x11 => ('w', 'W'),
            0x2D => ('x', 'X'),
            0x15 => ('y', 'Y'),
            0x2C => ('z', 'Z'),

            0x02 => ('1', '!'),
            0x03 => ('2', '@'),
            0x04 => ('3', '#'),
            0x05 => ('4', '$'),
            0x06 => ('5', '%'),
            0x07 => ('6', '^'),
            0x08 => ('7', '&'),
            0x09 => ('8', '*'),
            0x0A => ('9', '('),
            0x0B => ('0', ')'),

            0x39 => (' ', ' '),
            0x0C => ('-', '_'),
            0x0D => ('=', '+'),
            0x1A => ('[', '{'),
            0x1B => (']', '}'),
            0x27 => (';', ':'),
            0x28 => ('\'', '"'),
            0x33 => (',', '<'),
            0x34 => ('.', '>'),
            0x35 => ('/', '?'),
            0x29 => ('`', '~'),
            0x2B => ('\\', '|'),
            _ => return None,
        };
        Some(if shift { shifted } else { normal })
    }
}
