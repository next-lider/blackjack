#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod card;
mod game;

use crate::card::{Card, Suit};
use crate::game::{Game, RoundOutcome};
use eframe::egui;
use std::f32::consts::TAU;

const MAX_NAME_LEN: usize = 12;
const CARD_SIZE: (f32, f32) = (62.0, 88.0);
const PLAYER_CARD_STEP: (f32, f32) = (24.0, -12.0); // вправо и чуть вверх (лесенкой)
const DEALER_CARD_STEP: (f32, f32) = (26.0, 0.0); // дилеру — ровно в ряд

// Твои откалиброванные координаты фишек очков
const SCORE_CHIP_POS: [(f32, f32); 5] = [
    (0.236, 0.609),
    (0.360, 0.491),
    (0.500, 0.454),
    (0.640, 0.491),
    (0.764, 0.609),
];

// Координаты слотов для карт и кнопок выбора мест
const SEAT_SLOT_POS: [(f32, f32); 5] = [
    (0.185, 0.500),
    (0.335, 0.360),
    (0.500, 0.315),
    (0.665, 0.360),
    (0.815, 0.500),
];

// Позиции плашек имён над слотами карт
const NAME_POS: [(f32, f32); 5] = [
    (0.130, 0.390),
    (0.310, 0.245),
    (0.500, 0.205),
    (0.690, 0.245),
    (0.870, 0.390),
];

// В экранных координатах (Y вниз) отрицательный угол наклоняет вправо-вверх (/),
// положительный — вправо-вниз (\)
const NAME_ANGLES_DEG: [f32; 5] = [-39.0, -19.0, 0.0, 19.0, 39.0];

const DEALER_CARDS_POS: (f32, f32) = (0.500, 0.715);
const DEALER_CHIP_POS: (f32, f32) = (0.585, 0.715);
const SHUFFLE_BTN_POS: (f32, f32) = (0.282, 0.910);
const NEW_ROUND_BTN_POS: (f32, f32) = (0.7175, 0.925);
const START_BTN_POS: (f32, f32) = (0.500, 0.680);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Blackjack",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(BlackjackApp::new()))
        }),
    )
}

#[derive(PartialEq, Eq)]
enum TableMode {
    Setup,
    Playing,
}

struct BlackjackApp {
    mode: TableMode,
    selected_seats: [bool; 5],
    seat_names: [String; 5],
    editing_seat: Option<usize>,
    edit_just_opened: bool,
    game: Game,
    is_shuffled: bool,
}

impl BlackjackApp {
    fn new() -> Self {
        Self {
            mode: TableMode::Setup,
            selected_seats: [false; 5],
            seat_names: [
                "Игрок 1".into(),
                "Игрок 2".into(),
                "Игрок 3".into(),
                "Игрок 4".into(),
                "Игрок 5".into(),
            ],
            game: Game::start([true, false, false, false, false]), // заглушка до реального старта
            editing_seat: None,
            edit_just_opened: false,
            is_shuffled: false,
        }
    }
}

impl eframe::App for BlackjackApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let table_rect = ui.max_rect();
                egui::Image::new(egui::include_image!("assets/table.jpeg"))
                    .paint_at(ui, table_rect);

                let to_pos = |rx: f32, ry: f32| {
                    egui::pos2(
                        table_rect.left() + table_rect.width() * rx,
                        table_rect.top() + table_rect.height() * ry,
                    )
                };
                let scale = (table_rect.width() / 1280.0).min(table_rect.height() / 720.0);

                match self.mode {
                    TableMode::Setup => {
                        // Выбор мест прямо внутри жёлтых рамок 1..5
                        for seat in 0..5 {
                            let (sx, sy) = SEAT_SLOT_POS[seat];
                            let selected = self.selected_seats[seat];
                            let (color, label) = if selected {
                                (egui::Color32::from_rgba_unmultiplied(40, 170, 70, 210), "✓")
                            } else {
                                (egui::Color32::from_rgba_unmultiplied(30, 30, 30, 120), "+")
                            };

                            if seat_toggle_button(ui, to_pos(sx, sy), 26.0 * scale, color, label) {
                                self.selected_seats[seat] = !self.selected_seats[seat];
                            }
                        }

                        // Кнопка «Начать» появляется, только если выбрано >= 1 места
                        if self.selected_seats.iter().any(|&s| s) {
                            if overlay_button(
                                ui,
                                to_pos(START_BTN_POS.0, START_BTN_POS.1),
                                egui::vec2(180.0 * scale, 56.0 * scale),
                                egui::Color32::from_rgba_unmultiplied(20, 120, 50, 230),
                                egui::Stroke::new((2.5 * scale).max(1.0), egui::Color32::WHITE),
                                "Начать",
                                22.0 * scale,
                            ) {
                                self.game = Game::start(self.selected_seats);
                                self.editing_seat = None;
                                self.mode = TableMode::Playing;
                                self.is_shuffled = false;
                            }
                        }
                    }

                    TableMode::Playing => {
                        let round_over = self.game.is_round_over();
                        // Фишки очков игроков
                        for (i, player) in self.game.players.iter().enumerate() {
                            let (cx, cy) = SCORE_CHIP_POS[player.id];
                            let (chip_color, text_color) = if round_over {
                                match self.game.player_outcome(player) {
                                    RoundOutcome::Blackjack => (
                                        egui::Color32::from_rgb(235, 190, 40), // золотая
                                        egui::Color32::from_rgb(35, 25, 10),   // тёмный текст
                                    ),
                                    RoundOutcome::Win => (
                                        egui::Color32::DARK_GREEN, // победа
                                        egui::Color32::WHITE,
                                    ),
                                    RoundOutcome::Push => (
                                        egui::Color32::from_rgb(115, 65, 155), // ничья
                                        egui::Color32::WHITE,
                                    ),
                                    RoundOutcome::Lose => (
                                        egui::Color32::from_gray(85), // проигрыш
                                        egui::Color32::WHITE,
                                    ),
                                    RoundOutcome::Bust => (
                                        egui::Color32::from_rgb(175, 35, 35), // перебор
                                        egui::Color32::WHITE,
                                    ),
                                }
                            } else if i == self.game.current_player {
                                // Если тёмный текст на оранжевом покажется чётче, можно поставить from_rgb(35, 25, 10)
                                (egui::Color32::ORANGE, egui::Color32::WHITE)
                            } else if player.hand.strength > 21 {
                                (egui::Color32::from_rgb(175, 35, 35), egui::Color32::WHITE)
                            } else if player.is_passed {
                                (egui::Color32::from_gray(85), egui::Color32::WHITE)
                            } else {
                                (egui::Color32::DARK_BLUE, egui::Color32::WHITE)
                            };

                            draw_chip(
                                ui,
                                to_pos(cx, cy),
                                30.0 * scale,
                                chip_color,
                                text_color,
                                &player.hand.strength.to_string(),
                            );
                        }

                        //Карты игроков
                        let card_size = egui::vec2(CARD_SIZE.0 * scale, CARD_SIZE.1 * scale);
                        let p_step = egui::vec2(PLAYER_CARD_STEP.0 * scale, PLAYER_CARD_STEP.1 * scale);
                        let d_step = egui::vec2(DEALER_CARD_STEP.0 * scale, DEALER_CARD_STEP.1 * scale);

                        for player in &self.game.players {
                            let (sx, sy) = SEAT_SLOT_POS[player.id];
                            draw_hand(ui, to_pos(sx, sy), card_size, p_step, &player.hand.cards);
                        }

                        // Карты и счёт дилера
                        draw_hand(
                            ui,
                            to_pos(DEALER_CARDS_POS.0, DEALER_CARDS_POS.1),
                            card_size,
                            d_step,
                            &self.game.dealer.cards,
                        );
                        let (dealer_chip_color, dealer_text_color) = if round_over && self.game.dealer.strength > 21 {
                            (egui::Color32::from_rgb(175, 35, 35), egui::Color32::WHITE)
                        } else if round_over && self.game.dealer.is_blackjack() {
                            (
                                egui::Color32::from_rgb(235, 190, 40),
                                egui::Color32::from_rgb(35, 25, 10),
                            )
                        } else {
                            (egui::Color32::from_gray(75), egui::Color32::WHITE)
                        };

                        draw_chip(
                            ui,
                            to_pos(DEALER_CHIP_POS.0, DEALER_CHIP_POS.1),
                            24.0 * scale,
                            dealer_chip_color,
                            dealer_text_color,
                            &self.game.dealer.strength.to_string(),
                        );

                        // Основные кнопки
                        if !round_over {
                            if chip_button(
                                ui,
                                to_pos(0.32, 0.70),
                                42.0 * scale,
                                egui::Color32::DARK_GREEN,
                                "Взять",
                            ) {
                                self.is_shuffled = false;
                                Game::draw(&mut self.game.deck,
                                           &mut self.game.players[self.game.current_player].hand);
                                if self.game.players[self.game.current_player].hand.strength >= 21 {
                                    self.game.players[self.game.current_player].is_passed = true;
                                    Game::end_turn(&mut self.game);
                                }
                            }

                            if chip_button(
                                ui,
                                to_pos(0.68, 0.70),
                                42.0 * scale,
                                egui::Color32::DARK_RED,
                                "Пас",
                            ) {
                                self.game.players[self.game.current_player].is_passed = true;
                                Game::end_turn(&mut self.game);
                                self.is_shuffled = false;
                            }

                            if self.is_shuffled{
                                draw_banner(ui, to_pos(0.5, 0.575), "КОЛОДА ПЕРЕТАСОВАНА", 48.0 * scale, egui::Color32::RED, egui::Color32::from_black_alpha(190),);
                            }
                        }else {

                            // Прозрачная кнопка поверх колоды слева внизу
                            if overlay_button(
                                ui,
                                to_pos(SHUFFLE_BTN_POS.0, SHUFFLE_BTN_POS.1),
                                egui::vec2(86.0 * scale, 102.0 * scale),
                                egui::Color32::from_black_alpha(110),
                                egui::Stroke::new(
                                    (1.5 * scale).max(1.0),
                                    egui::Color32::from_white_alpha(140),
                                ),
                                "Перета-\nсовать",
                                14.0 * scale,
                            ) {
                                self.game = Game::start(self.selected_seats);
                            }

                            // Прозрачная кнопка поверх слота справа внизу
                            if overlay_button(
                                ui,
                                to_pos(NEW_ROUND_BTN_POS.0, NEW_ROUND_BTN_POS.1),
                                egui::vec2(98.0 * scale, 38.0 * scale),
                                egui::Color32::from_black_alpha(110),
                                egui::Stroke::new(
                                    (1.5 * scale).max(1.0),
                                    egui::Color32::from_white_alpha(140),
                                ),
                                "Новый\nраунд",
                                13.0 * scale,
                            ) {
                                if Game::new_round(&mut self.game) {
                                    self.is_shuffled = true;
                                }
                            }

                            if overlay_button(
                                ui,
                                to_pos(0.5, 0.9),
                                egui::vec2(160.0 * scale, 30.0 * scale),
                                egui::Color32::from_black_alpha(110),
                                egui::Stroke::new(
                                    (1.5 * scale).max(1.0),
                                    egui::Color32::from_white_alpha(140),
                                ),
                                "Добавить/Убрать игрока",
                                13.0 * scale,
                            ){
                                self.mode = TableMode::Setup;
                            }
                        }
                    }
                }

                // Подписи имён рисуем поверх карт и слотов
                for seat in 0..5 {
                    if self.selected_seats[seat] || self.mode == TableMode::Setup {
                        let (nx, ny) = NAME_POS[seat];
                        let bg = if self.selected_seats[seat] {
                            egui::Color32::from_black_alpha(150)
                        } else {
                            egui::Color32::from_black_alpha(65)
                        };

                        editable_name_badge(
                            ui,
                            seat,
                            to_pos(nx, ny),
                            egui::vec2(136.0 * scale, 28.0 * scale),
                            NAME_ANGLES_DEG[seat].to_radians(),
                            bg,
                            &mut self.seat_names[seat],
                            &mut self.editing_seat,
                            &mut self.edit_just_opened,
                            13.0 * scale,
                        );
                    }
                }
            });
    }
}

fn seat_toggle_button(
    ui: &mut egui::Ui,
    center: egui::Pos2,
    radius: f32,
    color: egui::Color32,
    text: &str,
) -> bool {
    let rect = egui::Rect::from_center_size(center, egui::vec2(radius * 2.0, radius * 2.0));
    let response = ui.allocate_rect(rect, egui::Sense::click());
    let hovered = response.hovered()
        && response
        .hover_pos()
        .is_some_and(|p| p.distance(center) <= radius);

    let fill = if hovered {
        color.gamma_multiply(1.2)
    } else {
        color
    };

    let painter = ui.painter();
    painter.circle_filled(center, radius, fill);
    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new((radius * 0.08).max(1.0), egui::Color32::from_white_alpha(200)),
    );
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional((radius * 1.1).max(10.0)),
        egui::Color32::WHITE,
    );

    response.clicked()
        && response
        .interact_pointer_pos()
        .is_some_and(|p| p.distance(center) <= radius)
}

fn draw_hand(
    ui: &egui::Ui,
    first_center: egui::Pos2,
    card_size: egui::Vec2,
    step: egui::Vec2,
    cards: &[Card],
) {
    let shift = step * (cards.len().saturating_sub(1) as f32 * 0.5);
    let first_top_left = first_center - card_size * 0.5 - shift;
    for (i, card) in cards.iter().enumerate() {
        let top_left = first_top_left + step * i as f32;
        draw_card(ui, top_left, card_size, card);
    }
}

fn draw_card(ui: &egui::Ui, top_left: egui::Pos2, size: egui::Vec2, card: &Card) {
    let rect = egui::Rect::from_min_size(top_left, size);
    let corner = egui::CornerRadius::same((size.x * 0.10).clamp(2.0, 255.0) as u8);
    let painter = ui.painter();

    // Лёгкая тень, чтобы карты в стопке не сливались
    let shadow_rect = rect.translate(egui::vec2(2.0, 2.0) * (size.x / 62.0));
    painter.rect_filled(shadow_rect, corner, egui::Color32::from_black_alpha(65));

    // Фон карты и рамка
    painter.rect_filled(rect, corner, egui::Color32::from_gray(250));
    painter.rect_stroke(
        rect,
        corner,
        egui::Stroke::new((size.x * 0.025).max(1.0), egui::Color32::from_gray(110)),
        egui::StrokeKind::Inside,
    );

    let color = match card.suit {
        Suit::Hearts | Suit::Diamonds => egui::Color32::from_rgb(200, 30, 30),
        Suit::Clubs | Suit::Spades => egui::Color32::from_gray(25),
    };

    let rank = card.rank.symbol();
    let suit = card.suit.symbol();

    // Номинал и масть столбиком в левом верхнем углу
    let pad_x = size.x * 0.20;
    painter.text(
        egui::pos2(rect.left() + pad_x, rect.top() + size.y * 0.04),
        egui::Align2::CENTER_TOP,
        rank,
        egui::FontId::proportional((size.x * 0.24).max(8.0)),
        color,
    );
    painter.text(
        egui::pos2(rect.left() + pad_x, rect.top() + size.y * 0.24),
        egui::Align2::CENTER_TOP,
        suit,
        egui::FontId::proportional((size.x * 0.22).max(8.0)),
        color,
    );

    // Крупная масть ближе к центру
    painter.text(
        rect.center() + egui::vec2(size.x * 0.08, size.y * 0.08),
        egui::Align2::CENTER_CENTER,
        suit,
        egui::FontId::proportional((size.x * 0.44).max(10.0)),
        color,
    );
}

fn rotate_vec(v: egui::Vec2, angle: f32) -> egui::Vec2 {
    let (sin, cos) = angle.sin_cos();
    egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

fn rotated_pill_points(center: egui::Pos2, size: egui::Vec2, angle: f32) -> Vec<egui::Pos2> {
    let r = size.y * 0.5;
    let half_inner = (size.x * 0.5 - r).max(0.0);
    let segs = 10;
    let mut pts = Vec::with_capacity((segs + 1) * 2);

    // Левая полуокружность (снизу -> влево -> вверх)
    for i in 0..=segs {
        let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i as f32 / segs as f32);
        let local = egui::vec2(-half_inner + r * a.cos(), r * a.sin());
        pts.push(center + rotate_vec(local, angle));
    }
    // Правая полуокружность (сверху -> вправо -> вниз)
    for i in 0..=segs {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i as f32 / segs as f32);
        let local = egui::vec2(half_inner + r * a.cos(), r * a.sin());
        pts.push(center + rotate_vec(local, angle));
    }
    pts
}

fn editable_name_badge(
    ui: &mut egui::Ui,
    seat: usize,
    center: egui::Pos2,
    size: egui::Vec2,
    angle: f32,
    bg_color: egui::Color32,
    name: &mut String,
    editing_seat: &mut Option<usize>,
    edit_just_opened: &mut bool,
    font_size: f32,
) {
    let is_editing = *editing_seat == Some(seat);

    if is_editing {
        // При вводе оставляем плашку горизонтальной для удобства
        let rect = egui::Rect::from_center_size(center, size);
        let corner = egui::CornerRadius::same((size.y * 0.5).clamp(0.0, 255.0) as u8);

        let painter = ui.painter();
        painter.rect_filled(rect, corner, egui::Color32::from_black_alpha(210));
        painter.rect_stroke(
            rect,
            corner,
            egui::Stroke::new(
                (1.5 * (size.y / 28.0)).max(1.0),
                egui::Color32::from_rgb(240, 200, 70),
            ),
            egui::StrokeKind::Inside,
        );

        let edit_rect = rect.shrink2(egui::vec2(size.y * 0.35, 2.0 * (size.y / 28.0)));
        let text_edit = egui::TextEdit::singleline(name)
            .frame(egui::Frame::NONE)
            .font(egui::FontId::proportional(font_size.max(8.0)))
            .text_color(egui::Color32::WHITE);

        let response = ui.put(edit_rect, text_edit);

        if *edit_just_opened {
            response.request_focus();
            *edit_just_opened = false;
        }

        if name.chars().count() > MAX_NAME_LEN {
            *name = name.chars().take(MAX_NAME_LEN).collect();
        }

        let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter_pressed || response.lost_focus() {
            let trimmed = name.trim().to_string();
            *name = if trimmed.is_empty() {
                format!("Игрок {}", seat + 1)
            } else {
                trimmed
            };
            *editing_seat = None;
        }
    } else {
        let pill_pts = rotated_pill_points(center, size, angle);
        let bbox = egui::Rect::from_points(&pill_pts);
        let response = ui.allocate_rect(bbox, egui::Sense::click());

        // Проверяем попадание мыши в локальных (неповёрнутых) координатах плашки
        let inside = |p: egui::Pos2| {
            let local = rotate_vec(p - center, -angle);
            local.x.abs() <= size.x * 0.5 && local.y.abs() <= size.y * 0.5
        };
        let hovered = response.hovered() && response.hover_pos().is_some_and(inside);
        let clicked = response.clicked() && response.interact_pointer_pos().is_some_and(inside);

        let fill = if hovered {
            bg_color.gamma_multiply(1.35)
        } else {
            bg_color
        };

        let painter = ui.painter();
        painter.add(egui::Shape::convex_polygon(pill_pts, fill, egui::Stroke::NONE));

        let pencil_size = (size.y * 0.44).max(7.0);
        let pencil_center =
            center + rotate_vec(egui::vec2(size.x * 0.5 - size.y * 0.48, 0.0), angle);

        let galley = painter.layout_no_wrap(
            name.clone(),
            egui::FontId::proportional(font_size.max(8.0)),
            egui::Color32::WHITE,
        );
        let local_text_offset = egui::vec2(-pencil_size * 0.45, 0.0) - galley.size() * 0.5;
        let text_pos = center + rotate_vec(local_text_offset, angle);

        let mut text_shape =
            egui::epaint::TextShape::new(text_pos, galley, egui::Color32::WHITE);
        text_shape.angle = angle;
        painter.add(text_shape);

        let pencil_color = if hovered {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_white_alpha(175)
        };
        draw_pencil(painter, pencil_center, pencil_size, angle, pencil_color);

        if clicked {
            *editing_seat = Some(seat);
            *edit_just_opened = true;
        }
    }
}

fn draw_pencil(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    angle: f32,
    color: egui::Color32,
) {
    let d = egui::vec2(1.0, -1.0) * (std::f32::consts::FRAC_1_SQRT_2 * size);
    let n = egui::vec2(1.0, 1.0) * (std::f32::consts::FRAC_1_SQRT_2 * size * 0.22);

    let back = -d * 0.45;
    let shoulder = d * 0.25;
    let tip = d * 0.55;
    let to_world = |v: egui::Vec2| center + rotate_vec(v, angle);

    painter.add(egui::Shape::convex_polygon(
        vec![
            to_world(back + n),
            to_world(back - n),
            to_world(shoulder - n),
            to_world(shoulder + n),
        ],
        color,
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            to_world(shoulder - n),
            to_world(shoulder + n),
            to_world(tip),
        ],
        color.gamma_multiply(0.75),
        egui::Stroke::NONE,
    ));
}

fn overlay_button(
    ui: &mut egui::Ui,
    center: egui::Pos2,
    size: egui::Vec2,
    bg_color: egui::Color32,
    stroke: egui::Stroke,
    text: &str,
    font_size: f32,
) -> bool {
    let rect = egui::Rect::from_center_size(center, size);
    let response = ui.allocate_rect(rect, egui::Sense::click());
    let fill = if response.hovered() {
        bg_color.gamma_multiply(1.3)
    } else {
        bg_color
    };

    let corner = (8.0 * (size.y / 48.0)).clamp(0.0, 255.0) as u8;
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(corner), fill);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(corner),
        stroke,
        egui::StrokeKind::Inside,
    );
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(font_size.max(8.0)),
        egui::Color32::WHITE,
    );

    response.clicked()
}

fn draw_chip(
    ui: &egui::Ui,
    center: egui::Pos2,
    radius: f32,
    color: egui::Color32,
    text_color: egui::Color32,
    text: &str,
) {
    let painter = ui.painter();
    painter.circle_filled(center, radius, color);

    let edge_width = radius * 0.16;
    let ring_r = radius - edge_width * 0.5;
    let dashes = 8;
    let step = TAU / dashes as f32;
    let dash_angle = step * 0.45;
    let arc_steps = 6;

    let dash_color = egui::Color32::from_gray(245);
    for i in 0..dashes {
        let start = i as f32 * step;
        let points: Vec<egui::Pos2> = (0..=arc_steps)
            .map(|s| {
                let a = start + dash_angle * (s as f32 / arc_steps as f32);
                egui::pos2(center.x + ring_r * a.cos(), center.y + ring_r * a.sin())
            })
            .collect();

        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(edge_width, dash_color),
        ));
    }

    let inner_gap = radius * 0.07;
    let inner_stroke = (radius * 0.035).max(1.0);
    painter.circle_stroke(
        center,
        radius - edge_width - inner_gap,
        egui::Stroke::new(inner_stroke, egui::Color32::from_white_alpha(140)),
    );

    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional((radius * 0.46).max(8.0)),
        text_color,
    );
}

fn chip_button(
    ui: &mut egui::Ui,
    center: egui::Pos2,
    radius: f32,
    color: egui::Color32,
    text: &str,
) -> bool {
    let rect = egui::Rect::from_center_size(center, egui::vec2(radius * 2.0, radius * 2.0));
    let response = ui.allocate_rect(rect, egui::Sense::click());

    let fill = if response.hovered()
        && response
        .hover_pos()
        .is_some_and(|p| p.distance(center) <= radius)
    {
        color.gamma_multiply(1.2)
    } else {
        color
    };

    draw_chip(ui, center, radius, fill, egui::Color32::WHITE, text);

    response.clicked()
        && response
        .interact_pointer_pos()
        .is_some_and(|p| p.distance(center) <= radius)
}

fn draw_banner(
    ui: &egui::Ui,
    center: egui::Pos2,
    text: &str,
    font_size: f32,
    text_color: egui::Color32,
    bg_color: egui::Color32,
) {
    let painter = ui.painter();
    let font = egui::FontId::proportional(font_size.max(8.0));
    let galley = painter.layout_no_wrap(text.to_string(), font, text_color);

    let pad = egui::vec2(font_size * 0.65, font_size * 0.3);
    let rect = egui::Rect::from_center_size(center, galley.size() + pad * 2.0);
    let corner = egui::CornerRadius::same((rect.height() * 0.35).clamp(2.0, 255.0) as u8);

    painter.rect_filled(rect, corner, bg_color);
    let text_pos = center - galley.size() * 0.5;
    painter.add(egui::epaint::TextShape::new(text_pos, galley, text_color));
}

