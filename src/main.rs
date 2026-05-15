use std::{collections::VecDeque, env::args};

fn main() -> Result<(), &'static str> {
    let args = args().collect::<Vec<String>>();

    let num: u128;

    let input = args.get(1);
    if let Some(value) = input {
        if let Ok(v) = value
            .replace("_", "")
            .replace(" ", "")
            .replace("-", "")
            .parse::<u128>()
        {
            num = v;
        } else {
            return Err("Argument must be a valid whole number");
        }
    } else {
        return Err("Required whole number as an argument");
    }

    if num == 0 {
        println!("nol");
        return Ok(());
    }

    let mut copy_num: u128 = num;
    let mut quotient: u128;
    let mut remainder: u128;

    let mut grouped_digs = VecDeque::new();
    let mut three_group = VecDeque::new();

    loop {
        quotient = copy_num / 10;
        remainder = copy_num % 10;

        copy_num = quotient;

        three_group.push_back(remainder);

        if three_group.len() == 3 {
            grouped_digs.push_back(std::mem::take(&mut three_group));
        }

        if quotient == 0 {
            break;
        };
    }

    if !three_group.is_empty() {
        grouped_digs.push_back(std::mem::take(&mut three_group));
    }

    let mut result_vec = VecDeque::new();

    for (group_ord, group) in grouped_digs.iter().enumerate() {
        let mut words = VecDeque::new();

        for (i, dig) in group.iter().enumerate() {
            match i {
                0 => {
                    let mapped = map_one(*dig);
                    if mapped != "" {
                        words.push_front(mapped.to_string());
                    }
                }
                1 => {
                    if *dig == 1 {
                        let mapped = map_teen((*dig * 10) + group[0]);
                        if mapped != "" {
                            words.push_front(mapped.to_string());
                            words.pop_back();
                        }
                    } else {
                        let mapped = map_one(*dig);
                        if mapped != "" {
                            words.push_front(format!("{} {}", mapped, "puluh"));
                        }
                    }
                }
                2 => {
                    let mapped = map_hundred(*dig * 100);
                    if mapped != "" {
                        words.push_front(mapped.to_string());
                    }
                }
                _ => panic!("Illegal state"),
            }
        }

        match group_ord {
            0 => (),
            1 => {
                if !words.is_empty() {
                    words.push_back(String::from("ribu"))
                }
            }
            2 => {
                if !words.is_empty() {
                    words.push_back(String::from("juta"))
                }
            }
            3 => {
                if !words.is_empty() {
                    words.push_back(String::from("miliar"))
                }
            }
            4 => {
                if !words.is_empty() {
                    words.push_back(String::from("triliun"))
                }
            }
            5 => {
                if !words.is_empty() {
                    words.push_back(String::from("kuadriliun"))
                }
            }
            _ => panic!("unimplemented yet"),
        }

        result_vec.push_front(words);
    }

    let result = result_vec
        .into_iter()
        .map(|i| {
            i.iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join(" ");

    println!(
        "{} {} {}",
        special_cond_pref(num),
        result.trim(),
        special_cond_suf(num)
    );

    return Ok(());
}

fn map_hundred(hundred: u128) -> &'static str {
    match hundred {
        0 => "",
        100 => "seratus",
        200 => "dua ratus",
        300 => "tiga ratus",
        400 => "empat ratus",
        500 => "lima ratus",
        600 => "enam ratus",
        700 => "tujuh ratus",
        800 => "delapan ratus",
        900 => "sembilan ratus",
        _ => panic!("Illegal state"),
    }
}

fn map_teen(teen: u128) -> &'static str {
    match teen {
        0 => "",
        11 => "sebelas",
        12 => "dua belas",
        13 => "tiga belas",
        14 => "empat belas",
        15 => "lima belas",
        16 => "enam belas",
        17 => "tujuh belas",
        18 => "delapan belas",
        19 => "sembilan belas",
        _ => panic!("Illegal state"),
    }
}

fn map_one(num: u128) -> &'static str {
    match num {
        0 => "",
        1 => "satu",
        2 => "dua",
        3 => "tiga",
        4 => "empat",
        5 => "lima",
        6 => "enam",
        7 => "tujuh",
        8 => "delapan",
        9 => "sembilan",
        _ => panic!("Illegal state"),
    }
}

fn special_cond_pref(num: u128) -> &'static str {
    if num == 19_000_000 {
        "Insyallah, akan terbuka"
    } else {
        ""
    }
}
fn special_cond_suf(num: u128) -> &'static str {
    if num == 19_000_000 {
        "lapangan pekerjaan!"
    } else {
        ""
    }
}
