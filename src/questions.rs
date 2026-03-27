use rand::prelude::SliceRandom;

pub struct QuestionData<'a> {
    pub question: &'a str,
    pub correct_answer: &'a str,
    pub wrong_answer1: &'a str,
    pub wrong_answer2: &'a str,
    pub wrong_answer3: &'a str,
}

pub const QUESTIONS: &[QuestionData] = &[
    QuestionData{
        question:"Who Threw Kazuya Mishima in a ravine when he was a child?",
        correct_answer:"Heihachi Mishima",
        wrong_answer1:"Kazuya Mishima",
        wrong_answer2:"Jin Kazama",
        wrong_answer3:"Kuma"
    },
    QuestionData{
        question:"What is the name of the mechanic that lets you deal a devastating blow when you are low on HP, introduce in Tekken 7?",
        correct_answer:"Rage Art",
        wrong_answer1:"Heat Smash",
        wrong_answer2:"Tag Assault",
        wrong_answer3:"Bound"
    },
    QuestionData{
        question:"Who is Jin Kazama's mom?",
        correct_answer:"Jun Kazama",
        wrong_answer1:"Kazumi Mishima",
        wrong_answer2:"Kuma",
        wrong_answer3:"Lili"
    },
    QuestionData{
        question:"What character from the Street Fighter series had a major role in the development of the Tekken series?",
        correct_answer:"Akuma",
        wrong_answer1:"Honda",
        wrong_answer2:"Chun-Li",
        wrong_answer3:"Ryu"
    },
    QuestionData{
        question:"What is the name of the martial arts tournament that takes place in each Tekken game?",
        correct_answer:"The King of Iron Fist Tournament",
        wrong_answer1:"Dead Or Alive tournament",
        wrong_answer2:"Mortal kombat",
        wrong_answer3:"The World Warrior Tournament"
    },
    QuestionData{
        question:"Which animal is Heihachi's personal guard and companion?",
        correct_answer:"Brown Bear",
        wrong_answer1:"Kangaroo",
        wrong_answer2:"Wolf",
        wrong_answer3:"Barracuda"
    },
    QuestionData{
        question:"What fictional conglomerate does the Mishima family own?",
        correct_answer:"Mishima Zaibatsu",
        wrong_answer1:"Honda",
        wrong_answer2:"G Corporation",
        wrong_answer3:"Violet Systems"
    },
    QuestionData{
        question:"What martial arts style does Eddie Gordo practice?",
        correct_answer:"Capoeira",
        wrong_answer1:"Boxing",
        wrong_answer2:"Judo",
        wrong_answer3:"Karate"
    },
    QuestionData{
        question:"In what game did Jin Kazama first appear as a playable character",
        correct_answer:"Tekken 3",
        wrong_answer1:"Tekken 2",
        wrong_answer2:"Tekken 4",
        wrong_answer3:"Tekken 5"
    }
];

pub fn get_random_question() -> Option<&'static QuestionData<'static>> {
    let mut rng = rand::thread_rng();
    QUESTIONS.choose(&mut rng)
}
