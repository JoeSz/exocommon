//! How near a name is to what somebody has typed: without accents, and with a letter that is wrong, missing or too much.

/// Small letters without accents.
pub fn plain(text: &str) -> String {
    const SAME: [(&str, char); 14] = [("áàâäãåă", 'a'), ("éèêëě", 'e'), ("íìîï", 'i'), ("óòôöõő", 'o'), ("úùûüűů", 'u'), ("ýÿ", 'y'), ("çčć", 'c'), ("ñň", 'n'), ("šșş", 's'), ("žźż", 'z'), ("řŕ", 'r'), ("ďđ", 'd'), ("ťțţ", 't'), ("łľĺ", 'l')];
    text.to_lowercase().chars().map(|one| SAME.iter().find(|(all, _)| all.contains(one)).map_or(one, |(_, plain)| *plain)).collect()
}

/// So many letters have to be changed until `word` begins with `wanted`. (Two that have changed places are one change.)
fn changes(word: &[char], wanted: &[char]) -> usize {
    let mut rows: Vec<Vec<usize>> = vec![(0..=word.len()).collect()];
    for (at, letter) in wanted.iter().enumerate() {
        let mut row = vec![at + 1];
        for (place, own) in word.iter().enumerate() {
            let mut best = (rows[at][place] + usize::from(own != letter)).min(rows[at][place + 1] + 1).min(row[place] + 1);
            if at > 0 && place > 0 && *own == wanted[at - 1] && word[place - 1] == *letter {
                best = best.min(rows[at - 1][place - 1] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    // (What follows after it in the word does not matter: it may be half typed.)
    rows[wanted.len()].iter().copied().min().unwrap_or(0)
}

/// 0: it stands in the name; 1: each word that was typed is nearly the beginning of one in the name. None: something else.
pub fn near(name: &str, wanted: &str) -> Option<u8> {
    let (name, wanted) = (plain(name), plain(wanted.trim()));
    if name.contains(&wanted) {
        return Some(0);
    }
    let words = |text: &str| text.split(|one: char| !one.is_alphanumeric()).filter(|word| !word.is_empty()).map(|word| word.chars().collect::<Vec<char>>()).collect::<Vec<_>>();
    let (names, wishes) = (words(&name), words(&wanted));
    let fits = |wish: &Vec<char>| {
        // (In a short word another letter makes another word.)
        let may = match wish.len() {
            ..4 => 0,
            4..8 => 1,
            _ => 2,
        };
        // (Many words are put together of others: "csomagfrissítés".)
        names.iter().any(|name| name.windows(wish.len()).any(|part| part == wish.as_slice()) || changes(name, wish) <= may)
    };
    (!wishes.is_empty() && wishes.iter().all(fits)).then_some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_meant() {
        for (name, wanted, found) in [
            ("Éjszakai csomagfrissítés", "csomag", Some(0)), ("Éjszakai csomagfrissítés", "ejszakai", Some(0)), ("Éjszakai csomagfrissítés", "csomgfrissites", Some(1)), ("Éjszakai csomagfrissítés", "csmoag", Some(1)),
            ("Éjszakai csomagfrissítés", "frissites ejszakai", Some(1)), ("Éjszakai csomagfrissítés", "csomag ejszaka", Some(1)), ("Az includes/greet.php hibás", "gret.php", Some(1)), ("Az includes/greet.php hibás", "cat", None),
            ("Übersetzungen", "ubersetz", Some(0)), ("Prices", "xyzz", None), ("Prices", "", Some(0)), ("Prices", "...", None),
        ] {
            assert_eq!(near(name, wanted), found, "{wanted} in {name}");
        }
    }
}
