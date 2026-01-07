use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq)]
enum CardState {
    FaceDown,
    FaceUp,
    Matched,
}

struct Card {
    id: usize,
    rect: Rect,
    state: CardState,
}

enum GameState {
    WaitingFirst,
    WaitingSecond(usize),
    Checking(usize, usize),
}

fn mouse_on_card(card: &Card) -> bool {
    let (mx, my) = mouse_position();
    card.rect.contains(vec2(mx, my))
}

fn draw_reset_button(rect: Rect, font: &Font) -> bool {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, DARKGRAY);

    let text = "CHƠI LẠI";
    let font_size = 24.0;
    let text_dim = measure_text(text, Some(font), font_size as u16, 1.0);

    let x = rect.x + (rect.w - text_dim.width) / 2.0;
    let y = rect.y + (rect.h + text_dim.height) / 2.0 - 5.0;

    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: font_size as u16,
            color: WHITE,
            ..Default::default()
        },
    );

    if is_mouse_button_pressed(MouseButton::Left) {
        let (mx, my) = mouse_position();
        rect.contains(vec2(mx, my))
    } else {
        false
    }
}

#[macroquad::main("Tro choi lat the bai")]
async fn main() {
    let mut game_won = false;
    let font = load_ttf_font("assets/fonts/NotoSans-Regular.ttf")
        .await
        .expect("Khong load duoc font");

    // Load card images
    let textures = vec![
        load_texture("assets/cards/bee.png").await.unwrap(),
        load_texture("assets/cards/cat.png").await.unwrap(),
        load_texture("assets/cards/cow.png").await.unwrap(),
        load_texture("assets/cards/dog.png").await.unwrap(),
        load_texture("assets/cards/elephant.png").await.unwrap(),
        load_texture("assets/cards/fox.png").await.unwrap(),
        load_texture("assets/cards/giraffe.png").await.unwrap(),
        load_texture("assets/cards/koala.png").await.unwrap(),
        load_texture("assets/cards/monkey.png").await.unwrap(),
        load_texture("assets/cards/turtle.png").await.unwrap(),
    ];
    // Load back image
    let back_texture = load_texture("assets/cards/back.png")
        .await
        .expect("Khong load duoc back.png");
    // Load win icon
    let win_icon = load_texture("assets/ui/confetti.png")
        .await
        .expect("Khong load duoc confetti");

    let mut cards: Vec<Card> = Vec::new();

    let mut ids: Vec<usize> = (0..textures.len()).flat_map(|i| vec![i, i]).collect();

    // Shuffle
    for i in 0..ids.len() {
        let j = gen_range(0, ids.len());
        ids.swap(i, j);
    }

    for (i, id) in ids.iter().enumerate() {
        let x = 60.0 + (i % 5) as f32 * 120.0;
        let y = 120.0 + (i / 5) as f32 * 120.0;

        cards.push(Card {
            id: *id,
            rect: Rect::new(x, y, 90.0, 90.0),
            state: CardState::FaceDown,
        });
    }

    let mut game_state = GameState::WaitingFirst;
    let mut check_time = 0.0;

    loop {
        clear_background(LIGHTGRAY);

        draw_text_ex(
            "TRÒ CHƠI LẬT THẺ BÀI",
            60.0,
            50.0,
            TextParams {
                font: Some(&font),
                font_size: 32,
                color: BLACK,
                ..Default::default()
            },
        );

        for card in &cards {
            match card.state {
                CardState::FaceDown => {
                    draw_rectangle_lines(
                        card.rect.x,
                        card.rect.y,
                        card.rect.w,
                        card.rect.h,
                        2.0,
                        DARKGRAY,
                    );
                    draw_texture_ex(
                        &back_texture,
                        card.rect.x + 10.0,
                        card.rect.y + 10.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(70.0, 70.0)),
                            ..Default::default()
                        },
                    );
                }
                CardState::FaceUp => {
                    draw_rectangle(card.rect.x, card.rect.y, card.rect.w, card.rect.h, WHITE);
                    draw_texture_ex(
                        &textures[card.id],
                        card.rect.x + 10.0,
                        card.rect.y + 10.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(70.0, 70.0)),
                            ..Default::default()
                        },
                    );
                }
                CardState::Matched => {
                    draw_rectangle(card.rect.x, card.rect.y, card.rect.w, card.rect.h, GREEN);
                    draw_texture_ex(
                        &textures[card.id],
                        card.rect.x + 10.0,
                        card.rect.y + 10.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(70.0, 70.0)),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        if game_won {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::new(0.0, 0.0, 0.0, 0.6),
            );

            draw_texture_ex(
                &win_icon,
                screen_width() / 2.0 - 32.0,
                screen_height() / 2.0 - 100.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(64.0, 64.0)),
                    ..Default::default()
                },
            );

            let text = " CHÚC MỪNG BÉ ĐÃ CHIẾN THẮNG! ";
            let font_size = 36.0;
            let dim = measure_text(text, Some(&font), font_size as u16, 1.0);

            draw_text_ex(
                text,
                (screen_width() - dim.width) / 2.0,
                screen_height() / 2.0,
                TextParams {
                    font: Some(&font),
                    font_size: font_size as u16,
                    color: YELLOW,
                    ..Default::default()
                },
            );
        }

        // Reset button
        let reset_rect = Rect::new(450.0, 40.0, 120.0, 40.0);
        if draw_reset_button(reset_rect, &font) {
            let mut ids: Vec<usize> = (0..textures.len()).flat_map(|i| vec![i, i]).collect();

            // Shuffle
            for i in 0..ids.len() {
                let j = gen_range(0, ids.len());
                ids.swap(i, j);
            }

            // Gán lại cho từng lá bài
            for (card, id) in cards.iter_mut().zip(ids.iter()) {
                card.id = *id;
                card.state = CardState::FaceDown;
            }

            game_state = GameState::WaitingFirst;
            game_won = false;
        }

        // Logic game
        match game_state {
            GameState::WaitingFirst => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    for (i, card) in cards.iter_mut().enumerate() {
                        if card.state == CardState::FaceDown && mouse_on_card(card) {
                            card.state = CardState::FaceUp;
                            game_state = GameState::WaitingSecond(i);
                            break;
                        }
                    }
                }
            }
            GameState::WaitingSecond(first) => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    for (i, card) in cards.iter_mut().enumerate() {
                        if i != first && card.state == CardState::FaceDown && mouse_on_card(card) {
                            card.state = CardState::FaceUp;
                            game_state = GameState::Checking(first, i);
                            check_time = get_time();
                            break;
                        }
                    }
                }
            }
            GameState::Checking(a, b) => {
                if get_time() - check_time > 1.0 {
                    if cards[a].id == cards[b].id {
                        cards[a].state = CardState::Matched;
                        cards[b].state = CardState::Matched;

                        if cards.iter().all(|c| c.state == CardState::Matched) {
                            game_won = true;
                        }
                    } else {
                        cards[a].state = CardState::FaceDown;
                        cards[b].state = CardState::FaceDown;
                    }
                    game_state = GameState::WaitingFirst;
                }
            }
        }

        next_frame().await;
    }
}
