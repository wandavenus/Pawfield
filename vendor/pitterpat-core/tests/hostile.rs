use pitterpat_core::cursor::Cursor;
use pitterpat_core::link::{Address, Version, pairs, query, slug};
use pitterpat_core::look::Look;
use pitterpat_core::policy::Policy;

const TRIES: usize = 40_000;
const SEEDS: [&str; 6] = [
    "fox.arctic.scarf.120",
    "chevron.sky",
    "1.52811.5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a",
    "v1.20.3",
    "look = cat.ginger&speed = 1.5\ncursor = off",
    "99999999999999999999.-1.NaN.é🦊\0",
];

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    fn spoil(&mut self, text: &str) -> String {
        let mut letters: Vec<char> = text.chars().collect();
        for _ in 0..=self.roll(6) {
            let at = self.roll(letters.len() + 1);
            match self.roll(3) {
                0 if at < letters.len() => drop(letters.remove(at)),
                1 if at < letters.len() => letters[at] = char::from(self.roll(256) as u8),
                _ => letters.insert(at, ['.', '=', '&', '#', '9', '-', '\n', 'é'][self.roll(8)]),
            }
        }
        letters.into_iter().collect()
    }
}

#[test]
fn spoiled_words_from_outside_are_refused_or_made_sound_but_never_crash() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    for i in 0..TRIES {
        let text = dice.spoil(SEEDS[i % SEEDS.len()]);
        if let Ok(look) = Look::parse(&text) {
            assert_eq!(Look::parse(&look.code()).as_ref(), Ok(&look), "{text:?}");
        }
        if let Ok(cursor) = Cursor::parse(&text) {
            assert_eq!(Cursor::parse(&cursor.code()).as_ref(), Ok(&cursor), "{text:?}");
        }
        if let Some(address) = Address::parse(&text) {
            let start = format!("http://127.0.0.1:{}/{}/", address.port, address.token);
            assert!(address.url("set").starts_with(&start) && address.token.len() == 32, "{text:?}");
        }
        if let Some(version) = Version::parse(&text) {
            let plain = version.to_string();
            assert!(plain.bytes().all(|b| b.is_ascii_digit() || b == b'.'), "{text:?}");
        }
        let _ = (query(pairs(&text)), slug(&text));
    }
}

#[test]
fn a_gait_file_of_the_wrong_length_is_refused_and_a_spoiled_one_does_not_crash() {
    let good = include_bytes!("../../../assets/gaits/cat.gait");
    let mut dice = Dice(7);
    for _ in 0..400 {
        let mut bytes = good.to_vec();
        for _ in 0..=dice.roll(40) {
            let at = dice.roll(bytes.len());
            bytes[at] = dice.roll(256) as u8;
        }
        bytes.truncate(good.len() - dice.roll(3) / 2);
        assert_eq!(Policy::decode(&bytes).is_some(), bytes.len() == good.len());
    }
    assert!(Policy::decode(&[]).is_none());
}
