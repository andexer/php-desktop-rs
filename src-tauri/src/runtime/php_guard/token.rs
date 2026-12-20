use std::fs;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

/*
 * Genera un token efímero de 64 caracteres hexadecimales (32 bytes).
 * Usa /dev/urandom cuando existe y fallback xorshift64* en otras plataformas.
 */
pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    let mut filled = false;

    if let Ok(mut file) = fs::File::open("/dev/urandom") {
        if file.read_exact(&mut bytes).is_ok() {
            filled = true;
        }
    }

    if !filled {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let pid = std::process::id() as u128;
        let mut seed = now ^ (pid << 64) ^ (pid * 0x9E3779B97F4A7C15);
        for b in bytes.iter_mut() {
            let mut x = seed as u64 ^ ((seed >> 64) as u64);
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            let mixed = x.wrapping_mul(0x2545F4914F6CDD1D);
            seed = seed
                .wrapping_add(mixed as u128)
                .rotate_left(17)
                ^ 0xD6E8FEB86659FD93;
            *b = (mixed & 0xFF) as u8;
        }
    }

    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}
