//! [`SearchWords`].

/// Words that say nothing about a subject, in the languages of the app.
const COMMON: &str = "a about after all also an and any are as at be been before but by can com como \
    con cuando da das de del desde do does dos e el ela ele elas eles em en entre era es esa essa \
    esse esta estas este esto estos eu every faz foi for from fue had has have hay how i if in into \
    is isso isto it its la las le lo los mais mas me mesmo meu more most muito muy na nas nao no \
    nos not o of on or os ou our para pela pelo pero por porque pra preciso puede qual quando que \
    quien quiero quero se sem ser seu she should si sim sin so sobre some son su sua such tem than \
    that the their them then there these they this those to todo todos tu um uma un una uno use usar \
    voce was we were what when where which who why will with would yo you your also favor please \
    pode podes fazer hacer make need necesito agora ahora now aqui here ainda aun still";
const MOST: usize = 24;
const SHORTEST: usize = 3;

/// What a person looks for, as beginnings of words without accents, so that “estornos” also finds
/// “estornar”.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchWords(Vec<String>);

impl SearchWords {
    /// Takes the words of a text that say something.
    #[must_use]
    pub fn of(text: &str) -> Self {
        let mut own: Vec<String> = Vec::new();
        for word in words_of(text) {
            if word.chars().count() < SHORTEST || COMMON.split_whitespace().any(|one| one == word) {
                continue;
            }
            let word = beginning(&word);
            if !own.contains(&word) {
                own.push(word);
            }
            if own.len() == MOST {
                break;
            }
        }
        Self(own)
    }

    /// The beginnings, in the order of the text.
    #[must_use]
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Which of them a text has, in the same order.
    #[must_use]
    pub fn found_in(&self, text: &str) -> Vec<bool> {
        let there: Vec<String> = words_of(text).collect();
        self.0.iter().map(|own| there.iter().any(|word| word.starts_with(own))).collect()
    }
}

/// Endings change with number, gender, and time. Short words are taken whole.
fn beginning(word: &str) -> String {
    let count = word.chars().count();
    // A name with digits is a name: `v2` is not `v`.
    let cut = match count {
        _ if word.chars().any(|own| own.is_ascii_digit()) => 0,
        0..=4 => 0,
        5 => 1,
        _ => 2,
    };
    word.chars().take(count - cut).collect()
}

fn words_of(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|own: char| !own.is_alphanumeric())
        .filter(|own| !own.is_empty())
        .map(|own| own.chars().flat_map(char::to_lowercase).map(without_accent).collect())
}

const fn without_accent(own: char) -> char {
    match own {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        own => own,
    }
}

#[cfg(test)]
mod tests {
    use super::SearchWords;

    #[test]
    fn it_keeps_what_says_something() {
        let words = SearchWords::of("Por que os estornos não funcionam na versão v2 da API?");
        assert_eq!(words.as_slice(), ["estorn", "funcion", "vers", "api"].map(str::to_owned));
        assert!(SearchWords::of("por que não é?").as_slice().is_empty());
    }

    #[test]
    fn it_finds_other_endings_and_accents() {
        let words = SearchWords::of("migração estornos");
        assert_eq!(words.found_in("Rode a MIGRACAO antes de estornar"), [true, true]);
        assert_eq!(words.found_in("Rode os testes"), [false, false]);
    }
}
