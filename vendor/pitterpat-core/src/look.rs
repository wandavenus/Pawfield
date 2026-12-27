use crate::animals::Species;
use crate::raster::Outline;
use crate::wear::Accessory;

pub const MIN_SIZE: u32 = 48;
pub const MAX_SIZE: u32 = 240;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub species: Species,
    pub coat: usize,
    pub accessory: Accessory,
    pub size: u32,
    pub outline: Outline,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            species: Species::Cat,
            coat: 0,
            accessory: Accessory::None,
            size: 96,
            outline: Outline::Sticker,
        }
    }
}

impl Look {
    pub fn coat_name(&self) -> &'static str {
        let coats = self.species.blueprint().coats;
        coats[self.coat % coats.len()].name
    }

    pub fn pixels_per_unit(&self) -> f32 {
        self.size.clamp(MIN_SIZE, MAX_SIZE) as f32
    }

    pub fn code(&self) -> String {
        format!(
            "{}.{}.{}.{}.{}",
            self.species.id(),
            self.coat_name(),
            self.accessory.id(),
            self.size,
            self.outline.id()
        )
    }

    pub fn parse(code: &str) -> Result<Look, String> {
        let mut look = Look::default();
        let mut words = code.trim().split('.').filter(|w| !w.is_empty());
        let first = words.next().ok_or("empty look")?;
        look.species = Species::from_id(first).ok_or_else(|| {
            let known: Vec<_> = Species::ALL.iter().map(|s| s.id()).collect();
            format!("no animal called {first:?}, try {}", known.join(", "))
        })?;
        let coats = look.species.blueprint().coats;
        for w in words {
            if let Some(i) = coats.iter().position(|c| c.name.eq_ignore_ascii_case(w)) {
                look.coat = i;
            } else if let Some(o) = Outline::from_id(w) {
                look.outline = o;
            } else if let Some(a) = Accessory::from_id(w) {
                look.accessory = a;
            } else if let Ok(px) = w.parse::<u32>() {
                look.size = px.clamp(MIN_SIZE, MAX_SIZE);
            } else {
                let coats: Vec<_> = coats.iter().map(|c| c.name).collect();
                let wear: Vec<_> = Accessory::ALL.iter().map(|a| a.id()).collect();
                return Err(format!(
                    "{w:?} is not a coat ({}), an accessory ({}), an outline or a size",
                    coats.join(", "),
                    wear.join(", ")
                ));
            }
        }
        Ok(look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_for_every_combination() {
        for species in Species::ALL {
            for coat in 0..species.blueprint().coats.len() {
                for accessory in Accessory::ALL {
                    for outline in Outline::ALL {
                        let look = Look { species, coat, accessory, size: 120, outline };
                        assert_eq!(Look::parse(&look.code()), Ok(look));
                    }
                }
            }
        }
    }

    #[test]
    fn short_codes_keep_the_defaults() {
        let look = Look::parse("fox.arctic").unwrap();
        assert_eq!((look.species, look.coat, look.size), (Species::Fox, 1, 96));
    }

    #[test]
    fn nonsense_is_explained() {
        assert!(Look::parse("unicorn").unwrap_err().contains("capybara"));
        assert!(Look::parse("cat.plaid").unwrap_err().contains("ginger"));
    }
}
