// Integers are stored as bits (binary digits), each of which is 0 or 1.
// Bitwise operators let us inspect or change those bits directly.
// These examples use u8: an unsigned integer with exactly eight bits.

fn is_odd(number: u8) -> bool {
    // AND with 0000_0001 keeps only the last bit. Odd numbers end in 1.
    number & 1 == 1
}

fn set_bit(value: u8, position: u32) -> u8 {
    // Shifting 1 left creates a mask with a 1 at the requested position.
    // Restrict positions to 0..8 because this value has only eight bits.
    assert!(position < u8::BITS, "bit position must be within a u8");
    value | (1 << position)
}

fn clear_bit(value: u8, position: u32) -> u8 {
    assert!(position < u8::BITS, "bit position must be within a u8");
    // NOT flips every bit; AND with this mask clears only the chosen bit.
    value & !(1 << position)
}

fn toggle_bit(value: u8, position: u32) -> u8 {
    assert!(position < u8::BITS, "bit position must be within a u8");
    // XOR flips a bit when the corresponding mask bit is 1.
    value ^ (1 << position)
}

fn main() {
    let value = 0b0000_1010_u8; // 10 in decimal; the `0b` prefix means binary.

    println!("value:        {value:08b} ({value})");
    println!("is odd:       {}", is_odd(value));
    println!("set bit 0:    {:08b}", set_bit(value, 0));
    println!("clear bit 3:  {:08b}", clear_bit(value, 3));
    println!("toggle bit 1: {:08b}", toggle_bit(value, 1));

    // A common use is storing several true/false options in one integer.
    // Each named mask represents one option (often called a flag).
    const READ: u8 = 0b0000_0001;
    const WRITE: u8 = 0b0000_0010;
    let permissions = READ | WRITE;
    println!("can write: {}", permissions & WRITE != 0);
}

#[cfg(test)]
mod tests {
    use super::{clear_bit, is_odd, set_bit, toggle_bit};

    #[test]
    fn bit_helpers_change_only_the_requested_bit() {
        assert!(is_odd(7));
        assert!(!is_odd(8));
        assert_eq!(set_bit(0b0000_0010, 0), 0b0000_0011);
        assert_eq!(clear_bit(0b0000_1010, 3), 0b0000_0010);
        assert_eq!(toggle_bit(0b0000_0010, 1), 0);
    }
}
