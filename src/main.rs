use std::process::exit;
use chrono::Datelike;

fn days(num: u32) -> chrono::Days {
    chrono::Days::new(num as u64)
}

fn print_current() {
    let now = chrono::offset::Local::now();
    let first = now.with_day(1).unwrap();
    let first_day = first.weekday().number_from_monday();
    let week_number = first.iso_week().week();
    let prev_month_days = first.checked_sub_days(days(1)) // get prev month
                               .unwrap()
                               .num_days_in_month() as u32;

    // Print headers
    println!("{: ^25}", now.format("%B %Y"));
    println!("\x1b[1m\x1b[4m     Mo Tu We Th Fr Sa Su\x1b[0m");

    // Print first line
    print!("\x1b[3m\x1b[90m{: >2}\x1b[0m │ ", week_number);
    // Print last days from previous month...
    for i in 0..(first_day - 1) {
        print!("\x1b[2m{: >2}\x1b[0m ", prev_month_days - (first_day - 2 - i));
    }
    for i in (first_day - 1)..7 {
        if now.day() == i {
            print!("\x1b[94m{: >2}\x1b[0m ", i)
        } else {
            print!("{: >2} ", i);
        }
    }
    println!();

    // Print remaining lines
    let days_left_in_week = days(7 - first_day);
    let mut next = first.checked_add_days(days_left_in_week).unwrap();
    let one_week = days(7);
    while next.month() == now.month() {

        print!("\x1b[3m\x1b[90m{: >2}\x1b[0m │ ", next.iso_week().week() + 1);
        let num_days_in_month = next.num_days_in_month() as u32;

        for i in 1..8 {
            let today = next.day() + i;
            if today > num_days_in_month {
                print!("\x1b[2m{: >2}\x1b[0m ", today - num_days_in_month);
            } else if now.day() == today {
                print!("\x1b[94m{: >2}\x1b[0m ", today)
            } else {
                print!("{: >2} ", today);
            }
        }
        println!();
        next = next.checked_add_days(one_week).unwrap();
    }
}

fn print_month(month: u32, year: i32) {
    let mut now = chrono::offset::Local::now();
    if now.month() == month && now.year() == year {
        print_current();
        return;
    }
    now = now.with_month(month).unwrap();
    now = now.with_year(year).unwrap();
    let first = now.with_day(1).unwrap();
    let first_day = first.weekday().number_from_monday();
    let week_number = first.iso_week().week();
    let prev_month_days = first.checked_sub_days(days(1)) // get prev month
                               .unwrap()
                               .num_days_in_month() as u32;

    // Print headers
    println!("{: ^25}", now.format("%B %Y"));
    println!("\x1b[1m\x1b[4m     Mo Tu We Th Fr Sa Su\x1b[0m");

    // Print first line
    print!("\x1b[3m\x1b[90m{: >2}\x1b[0m │ ", week_number);
    // Print last days from previous month...
    for i in 0..(first_day - 1) {
        print!("\x1b[2m{: >2}\x1b[0m ", prev_month_days - (first_day - 2 - i));
    }
    for i in 1..(9 - first_day) {
        print!("{: >2} ", i);
    }
    println!();

    // Print remaining lines
    let days_left_in_week = days(7 - first_day);
    let mut next = first.checked_add_days(days_left_in_week).unwrap();
    let one_week = days(7);
    while next.month() == now.month() {

        print!("\x1b[3m\x1b[90m{: >2}\x1b[0m │ ", next.iso_week().week() + 1);
        let num_days_in_month = next.num_days_in_month() as u32;

        for i in 1..8 {
            let today = next.day() + i;
            if today > num_days_in_month {
                print!("\x1b[2m{: >2}\x1b[0m ", today - num_days_in_month);
            } else {
                print!("{: >2} ", today);
            }
        }
        println!();
        next = next.checked_add_days(one_week).unwrap();
    }
}

fn month_str_to_num(month: String) -> u32 {
    let trimmed = month.trim();
    let lowered = trimmed.to_lowercase();
    let substr = lowered.get(0..3).unwrap_or("");
    println!("month_str_to_num: Sanitised month is '{}'", substr);
    match substr {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => 0,
    }
}

fn main() {
    let mut args: Vec<String> = Vec::new();
    std::env::args().skip(1).for_each(|arg| args.push(arg));
    let month_index = 0;
    let year_index = 1;
    let now = chrono::offset::Local::now();
    let (month, year) = match args.len() {
        0 => {
            (now.month(), now.year())
        }
        1 => {
            match args[0].clone().as_str() {
                "-h" | "--help" => {
                    println!("Usage: cal [<month> [<year>]]");
                    exit(0);
                },
                _ => (month_str_to_num(args[month_index].clone()), 2026)
            }
        }
        2 => {
            let m = month_str_to_num(args[month_index].clone());
            let arg2 = args[year_index].clone();
            let s = arg2.parse::<i32>();
            if s.is_err() {
                eprintln!("Could not parse {} as a year.", arg2);
                exit(1);
            }
            (m, s.unwrap())
        }
        _ => {
            eprintln!("Too many arguments.");
            exit(1);
        }
    };

    if month == 0 {
        eprintln!("Could not accept {} as a month name.", args[0]);
        exit(1);
    }
    if now.month() == month && now.year() == year {
        print_current();
    } else {
        print_month(month, year);
    }
}
