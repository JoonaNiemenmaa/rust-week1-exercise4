use rand::RngExt;

fn receive_random() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(0..=10)
}

fn measure_luck(num: i32) -> &'static str {
    if num > 3 {
        "You were UNLUCKY!"
    } else {
        "You were LUCKY!"
    }
}

fn main() {
    let mut count: i32 = 0;

    loop {
        count += 1;

        let random = receive_random();

        println!(
            "{}",
            match random {
                1..=3 => "Low...",
                4..=6 => "Middle!",
                7..=9 => "High!!",
                10 => "Jackpot!!!",
                _ => "Uncovered",
            }
        );

        if random == 10 {
            break;
        }
    }

    println!("{}", measure_luck(count));
}
