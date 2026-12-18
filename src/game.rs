use crate::card::*;
use rand::prelude::SliceRandom;
pub struct Hand {
    pub cards: Vec<Card>,
    pub strength: u8,
}
impl Hand {
    pub fn is_blackjack(&self) -> bool {
        self.strength == 21 && self.cards.len() == 2
    }
    pub fn strength_of_hand(&mut self) {
        let mut res: u8 = 0;
        let mut aces: u8 = 0;
        for card in &self.cards {
            if card.rank == Rank::Ace {
                aces += 1
            }
            res += card.rank.value();
        }

        while aces > 0 && res > 21 {
            res -= 10;
            aces -= 1;
        }

        self.strength = res;
    }
}
pub struct Player {
    pub id: usize,
    pub hand: Hand,
    pub is_passed: bool,
}
pub struct Game {
    pub deck: Vec<Card>,
    pub players: Vec<Player>,
    pub dealer: Hand,
    pub current_player: usize,
}
impl Game {
    pub fn start(seats: [bool; 5]) -> Game {
        let mut deck = Self::new_deck();
        let mut count_of_players: u8 = 0;
        let mut num_of_seat = Vec::new();
        for i in 0..5 {
            if seats[i] {
                count_of_players += 1;
                num_of_seat.push(i);
            }
        }

        let mut players: Vec<Player> = Vec::with_capacity(count_of_players as usize);
        let mut dealer: Hand = Hand {
            cards: Vec::new(),
            strength: 0,
        };
        for i in 0..count_of_players {
            let mut player = Player {
                id: num_of_seat[i as usize],
                hand: Hand {
                    cards: Vec::new(),
                    strength: 0,
                },
                is_passed: false,
            };
            Self::draw(&mut deck, &mut player.hand);
            Self::draw(&mut deck, &mut player.hand);
            players.push(player);
        }
        Self::draw(&mut deck, &mut dealer);
        Game {
            deck,
            players,
            dealer,
            current_player: 0,
        }
    }
    pub fn new_round(self: &mut Game) -> bool {
        let mut is_shuffle = false;
        if self.deck.len() <= min_cards_for_round(self.players.len()) {
            self.deck = Self::new_deck();
            is_shuffle = true;
        }
        for player in &mut self.players {
            player.hand = Hand {
                cards: Vec::new(),
                strength: 0,
            };
            player.is_passed = false;
            Self::draw(&mut self.deck, &mut player.hand);
            Self::draw(&mut self.deck, &mut player.hand);
        }
        self.current_player = 0;
        self.dealer = Hand {
            cards: Vec::new(),
            strength: 0,
        };
        Self::draw(&mut self.deck, &mut self.dealer);
        is_shuffle
    }
    pub fn draw(deck: &mut Vec<Card>, hand: &mut Hand) {
        if let Some(card) = deck.pop() {
            hand.cards.push(card);
            hand.strength_of_hand();
        }
    }

    pub fn new_deck() -> Vec<Card> {
        let mut deck: Vec<Card> = Vec::with_capacity(52);
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                deck.push(Card { suit, rank });
            }
        }
        deck.shuffle(&mut rand::rng());
        deck
    }

    pub fn next_player(&mut self) -> bool {
        let total = self.players.len();
        for _ in 0..total {
            self.current_player = (self.current_player + 1) % total;
            if !self.players[self.current_player].is_passed {
                return true; // нашли активного игрока
            }
        }
        false // все спасовали
    }

    pub fn dealer_logic(&mut self) {
        while self.dealer.strength < 17 {
            Self::draw(&mut self.deck, &mut self.dealer);
        }
    }
    pub fn end_turn(&mut self) {
        // наверное стоит перенести в game.rs и переименовать получше
        if !self.next_player() {
            self.dealer_logic();
        }
    }

    pub fn is_round_over(&self) -> bool {
        self.players.iter().all(|p| p.is_passed)
    }
    pub fn player_outcome(&self, player: &Player) -> RoundOutcome {
        if player.hand.strength > 21 {
            return RoundOutcome::Bust;
        }

        let p_bj = player.hand.is_blackjack();
        let d_bj = self.dealer.is_blackjack();

        if p_bj && !d_bj {
            RoundOutcome::Blackjack
        } else if !p_bj && d_bj {
            RoundOutcome::Lose
        } else if p_bj && d_bj {
            RoundOutcome::Push
        } else if self.dealer.strength > 21 || player.hand.strength > self.dealer.strength {
            RoundOutcome::Win
        } else if player.hand.strength < self.dealer.strength {
            RoundOutcome::Lose
        } else {
            RoundOutcome::Push
        }
    }
}
fn min_cards_for_round(players: usize) -> usize {
    match players {
        0 => 0,
        1 => 17,
        n => 14 + n * 4, // 22, 26, 30, 34 для 2..=5 мест
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundOutcome {
    Blackjack,
    Win,
    Push, // ничья
    Lose,
    Bust, // перебор
}