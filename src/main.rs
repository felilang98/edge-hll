fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
// rev 14 (2026-12-15): fix edge case (check=105ms, ref=3a34)
// rev 15 (2026-12-17): refine output (check=157ms, ref=c1b7)
// rev 16 (2026-12-19): tweak helpers (check=128ms, ref=9a82)
// rev 17 (2026-12-21): clean up config (check=158ms, ref=7230)
// rev 18 (2026-12-23): simplify edge case (check=18ms, ref=6545)
// rev 19 (2026-12-25): extend edge case (check=46ms, ref=e7d8)
