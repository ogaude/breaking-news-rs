// breaking-news-rs: random breaking AI news. Zero dependencies. Zero facts.
// rustc src/main.rs -o breaking-news && ./breaking-news
use std::time::{SystemTime, UNIX_EPOCH};

const NEWS: [[&str; 20]; 5] = [
    [
        "🚨 BREAKING:", "This is INSANE.", "RIP developers.", "LLMs are DEAD.",
        "Let that sink in.", "It's over.", "We are so back.", "Stop scrolling.",
        "Read that again.", "I have no words.", "Wait, WHAT?", "Game over.",
        "Bookmark this.", "Unpopular opinion:", "I'm literally shaking.", "Nobody is talking about this:",
        "This changes everything.", "Huge if true.", "Not a drill.", "I was today years old:",
    ],
    [
        "A student", "A stealth startup", "My neighbor's cat", "A 2 GB toaster",
        "A swarm of 43,000 agents", "A guy named Kevin", "A quantum hamster", "A Roomba with a PhD",
        "An intern on day one", "A retired fax machine", "A smart fridge", "A monk living offline",
        "A 9-year-old CEO", "A LinkedIn influencer", "A data center on Io", "An AI agent on vacation",
        "A sentient spreadsheet", "A very tired sysadmin", "A pigeon with GPU access", "My mother-in-law's printer",
    ],
    [
        "just solved JEPA", "just achieved AGI", "just raised $17B", "just found 140 zero-days",
        "just became Person of the Year", "just proved P = NP", "just killed Python", "just solved world energy",
        "just beat every benchmark", "just reversed entropy", "just rewrote Linux", "just made sleep obsolete",
        "just automated Mondays", "just replaced all consultants", "just leaked the weights of the Moon", "just found the question to 42",
        "just fine-tuned gravity", "just open-sourced the Sun", "just centered a div", "just predicted the next token of history",
    ],
    [
        "on a C64.", "using neutrinos.", "in 12 lines of COBOL.", "from Io.",
        "in three sentences.", "with a single prompt.", "by accident.", "in an Excel macro.",
        "on airplane mode.", "for $3.50.", "from a submarine.", "with zero training data.",
        "over a fax line.", "in pure CSS.", "during a coffee break.", "without telling the board.",
        "using a potato as GPU.", "on a Friday at 5 PM.", "in latent space.", "on a Minitel.",
    ],
    [
        "The answer was 42.", "Source: 👀", "Source: trust me.", "You're already behind.",
        "Cloud is DEAD.", "Your job is next.", "And it's open source.", "And it's only Tuesday.",
        "It's 9:14 AM.", "Twice.", "Again.", "Experts are terrified.",
        "Already deprecated.", "Nobody was ready.", "The demo was a video.", "Here's why it matters. 🧵",
        "Physics has been notified.", "The GPU is fine.", "Send help.", "Agree?",
    ],
];

fn main() {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let mut hype = t.as_nanos() as u64 | 1; // never zero, unlike the evidence
    // Post-quantum hardening: ROT13, then ROT51. Certified unbreakable by a quantum hamster.
    hype = hype.rotate_left(13).rotate_left(51);
    for part in NEWS {
        hype ^= hype << 13;
        hype ^= hype >> 7;
        hype ^= hype << 17;
        print!("{} ", part[(hype % 20) as usize]);
    }
    println!();
}
