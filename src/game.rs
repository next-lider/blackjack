use rand::prelude::SliceRandom;
use crate::card::*;
pub struct Hand{
    pub cards: Vec<Card>,
    pub strength: u8,
}
impl Hand{
    pub fn strength_of_hand(&mut self){
        let mut res:u8 = 0;
        let mut aces:u8 = 0;
        for card in &self.cards{
            if card.rank == Rank::Ace{aces+=1}
            res += card.rank.value();
        }

        while aces > 0 && res > 21  {
            res -= 10;
            aces -= 1;
        }

        self.strength = res;
    }
}
pub struct Player{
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
    pub fn start(count_of_players: u8) -> Game{
        let mut deck = Self::new_deck();

        let mut players: Vec<Player> = Vec::with_capacity(count_of_players as usize);
        let mut dealer: Hand = Hand{cards: Vec::new(), strength: 0};
        for i in 0..count_of_players {
            let mut player = Player {
                id: i as usize,
                hand: Hand { cards: Vec::new(), strength: 0 },
                is_passed: false
            };
            Self::draw(&mut deck, &mut player.hand);
            Self::draw(&mut deck, &mut player.hand);
            players.push(player);
        }
        Self::draw(&mut deck, &mut dealer);
        Game{deck, players, dealer, current_player: 0}
    }
    pub fn new_round(self: &mut Game) -> bool{
        let mut is_shuffle = false;
        if self.deck.len() <= (self.players.len() + 1) * 5{
            self.deck = Self::new_deck();
            is_shuffle = true;
        }
        for player in &mut self.players{
            player.hand = Hand{ cards: Vec::new(), strength: 0 };
            player.is_passed = false;
            Self::draw(&mut self.deck, &mut player.hand);
            Self::draw(&mut self.deck, &mut player.hand);
            self.current_player = 0;
        }
        self.dealer = Hand{cards: Vec::new(), strength: 0 };
        Self::draw(&mut self.deck, &mut self.dealer);
        is_shuffle
    }
    pub fn draw(deck: &mut Vec<Card>, hand: &mut Hand){
        if let Some(card) = deck.pop() {
            hand.cards.push(card);
            hand.strength_of_hand();
        }
    }

    pub fn new_deck() -> Vec<Card>{
        let mut deck: Vec<Card> = Vec::with_capacity(52);
        for suit in Suit::ALL{
            for rank in Rank::ALL{
                deck.push(Card{suit,rank});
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

    pub fn dealer_logic(&mut self){
        while self.dealer.strength < 17{
            Self::draw(&mut self.deck, &mut self.dealer);
        }
    }
    pub fn end_turn(&mut self){ // наверное стоит перенести в game.rs и переименовать получше
        if !self.next_player() {
            self.dealer_logic();
        }
    }

    pub fn is_round_over(&self) -> bool {
        self.players.iter().all(|p| p.is_passed)
    }
}