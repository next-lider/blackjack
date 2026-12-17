mod game;
mod card;

use std::io;
use crate::game::Game;

fn main() {
    let count = loop {
        println!("Сколько игроков?(от 1 до 6)");
        let n = input();
        if (1..6).contains(&n) {break n;}
    };
    let mut game = Game::start(count);
    game_logic(&mut game);
}



fn output_commands(){
    println!("Команды:");
    println!("1 - Взять карту   2 - Пас     3 - Следующий игрок");
    println!("9 - Новый раунд   0 - Перетасовать колоду");
}
fn output_data(game: &Game) {
    let mut players = Vec::new();
    let mut hands = Vec::new();
    let mut strengths = Vec::new();

    for (i, player) in game.players.iter().enumerate() {
        let p_str = format!("Игрок {}", i + 1);
        let h_str = player.hand.cards
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let s_str = player.hand.strength.to_string();

        // Берём максимальную ширину колонки для этого игрока
        let w = p_str.chars().count()
            .max(h_str.chars().count())
            .max(s_str.chars().count());

        players.push(format!("{p_str:<w$}"));
        hands.push(format!("{h_str:<w$}"));
        strengths.push(format!("{s_str:<w$}"));
    }

    println!("\n{}", players.join(" | "));
    println!("{}", hands.join(" | "));
    println!("{}", strengths.join(" | "));

    let cards_str: Vec<String> = game.dealer.cards.iter().map(|c| c.to_string()).collect();
    let cards_str = cards_str.join(", ");
    println!("Диллер: {} | {}", cards_str, game.dealer.strength);
    println!("Текущий игрок: Игрок {}", game.current_player + 1);
}

fn input() -> u8 {
    loop {
        let mut buf = String::new();
        io::stdin().read_line(&mut buf).expect("Ошибка чтения");
        if let Ok(num) = buf.trim().parse::<u8>() {
            return num;
        }
        println!("Введи число:");
    }
}

pub fn game_logic(game: &mut Game){
    loop {
        output_data(game);
        output_commands();
        let command = input();
        match command {
            1 => {
                if !game.players[game.current_player].is_passed {
                    Game::draw(&mut game.deck, &mut game.players[game.current_player].hand);
                    if game.players[game.current_player].hand.strength >= 21 {
                        game.players[game.current_player].is_passed = true;
                        game.end_turn();
                    }
                } else {
                    println!("\n\x1b[31m Раунд окончен! Нажми 9 для нового раунда.\x1b[0m");
                }
            },
            2 => {
                game.players[game.current_player].is_passed = true;
                game.end_turn();
            },
            3 => game.end_turn(),
            9 => if game.new_round() {println!("!!!КОЛОДА ПЕРЕТАСОВАНА!!!");},
            0 => *game = Game::start(game.players.len() as u8), //надо сделать чтоб можно было менять кол-во игроков
            _ => println!("Неизвестная команда!")
        }
    }
}



