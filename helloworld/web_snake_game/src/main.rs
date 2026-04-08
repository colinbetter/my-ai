use yew::prelude::*;
use wasm_bindgen::prelude::*;
use web_sys::console;
use rand::Rng;
use gloo_timers::callback::Interval;

const GRID_SIZE: usize = 20;
const CELL_SIZE: usize = 20;
const INITIAL_SNAKE_LENGTH: usize = 3;
const INITIAL_SPEED: u32 = 150; // ms per move

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Position {
    x: usize,
    y: usize,
}

#[derive(Clone, PartialEq)]
struct Snake {
    body: Vec<Position>,
    direction: Direction,
    next_direction: Direction,
}

impl Snake {
    fn new() -> Self {
        let mut body = Vec::new();
        let start_x = GRID_SIZE / 2;
        let start_y = GRID_SIZE / 2;

        for i in 0..INITIAL_SNAKE_LENGTH {
            body.push(Position {
                x: start_x,
                y: start_y.saturating_sub(i),
            });
        }

        Self {
            body,
            direction: Direction::Down,
            next_direction: Direction::Down,
        }
    }

    fn head(&self) -> Position {
        self.body[0]
    }

    fn move_forward(&mut self) {
        let head = self.head();
        let new_head = match self.direction {
            Direction::Up => Position {
                x: head.x,
                y: head.y.wrapping_sub(1) % GRID_SIZE,
            },
            Direction::Down => Position {
                x: head.x,
                y: (head.y + 1) % GRID_SIZE,
            },
            Direction::Left => Position {
                x: head.x.wrapping_sub(1) % GRID_SIZE,
                y: head.y,
            },
            Direction::Right => Position {
                x: (head.x + 1) % GRID_SIZE,
                y: head.y,
            },
        };

        self.body.insert(0, new_head);
        self.body.pop();
    }

    fn grow(&mut self) {
        let tail = *self.body.last().unwrap_or(&self.head());
        self.body.push(tail);
    }

    fn change_direction(&mut self, new_direction: Direction) {
        // Prevent 180-degree turns
        match (self.direction, new_direction) {
            (Direction::Up, Direction::Down) |
            (Direction::Down, Direction::Up) |
            (Direction::Left, Direction::Right) |
            (Direction::Right, Direction::Left) => return,
            _ => {}
        }
        self.next_direction = new_direction;
    }

    fn update_direction(&mut self) {
        self.direction = self.next_direction;
    }

    fn check_collision(&self) -> bool {
        let head = self.head();

        // Check collision with self (skip head)
        for segment in self.body.iter().skip(1) {
            if head.x == segment.x && head.y == segment.y {
                return true;
            }
        }
        false
    }
}

#[derive(Clone, PartialEq)]
struct Food {
    position: Position,
}

impl Food {
    fn new() -> Self {
        Self {
            position: Position {
                x: rand::thread_rng().gen_range(0..GRID_SIZE),
                y: rand::thread_rng().gen_range(0..GRID_SIZE),
            }
        }
    }

    fn respawn(&mut self, snake: &Snake) {
        loop {
            self.position = Position {
                x: rand::thread_rng().gen_range(0..GRID_SIZE),
                y: rand::thread_rng().gen_range(0..GRID_SIZE),
            };

            // Ensure food doesn't spawn on snake
            if !snake.body.iter().any(|segment|
                segment.x == self.position.x && segment.y == self.position.y) {
                break;
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct Game {
    snake: Snake,
    food: Food,
    score: u32,
    game_over: bool,
    speed: u32,
}

impl Game {
    fn new() -> Self {
        let snake = Snake::new();
        let mut food = Food::new();

        // Ensure food doesn't spawn on snake initially
        while snake.body.iter().any(|segment|
            segment.x == food.position.x && segment.y == food.position.y) {
            food.respawn(&snake);
        }

        Self {
            snake,
            food,
            score: 0,
            game_over: false,
            speed: INITIAL_SPEED,
        }
    }

    fn update(&mut self) {
        if self.game_over {
            return;
        }

        self.snake.update_direction();
        self.snake.move_forward();

        // Check collision with self
        if self.snake.check_collision() {
            self.game_over = true;
            console::log_1(&"Game Over!".into());
            return;
        }

        // Check collision with food
        let head = self.snake.head();
        if head.x == self.food.position.x && head.y == self.food.position.y {
            self.snake.grow();
            self.score += 10;
            self.food.respawn(&self.snake);

            // Increase speed every 50 points
            if self.score % 50 == 0 && self.speed > 50 {
                self.speed = self.speed.saturating_sub(20);
            }
        }
    }

    fn handle_key(&mut self, key: &str) {
        if self.game_over {
            if key == " " {
                *self = Game::new();
            }
            return;
        }

        match key {
            "ArrowUp" | "w" | "W" | "KeyW" => self.snake.change_direction(Direction::Up),
            "ArrowDown" | "s" | "S" | "KeyS" => self.snake.change_direction(Direction::Down),
            "ArrowLeft" | "a" | "A" | "KeyA" => self.snake.change_direction(Direction::Left),
            "ArrowRight" | "d" | "D" | "KeyD" => self.snake.change_direction(Direction::Right),
            " " | "Space" => self.update(), // Space for manual step (debug)
            _ => {}
        }
    }
}

#[derive(Properties, PartialEq)]
struct GameProps {
    game: UseStateHandle<Game>,
}

#[function_component]
fn GameComponent(props: &GameProps) -> Html {
    let game = props.game.clone();
    let game_state = (*game).clone();

    // Keyboard event handling
    {
        let game = game.clone();
        use_effect_with((), move |_| {
            let closure = Closure::wrap(Box::new(move |event: web_sys::KeyboardEvent| {
                event.prevent_default();
                let key = event.code();
                let mut game_mut = (*game).clone();
                game_mut.handle_key(&key);
                game.set(game_mut);
            }) as Box<dyn FnMut(_)>);

            let window = web_sys::window().unwrap();
            let document = window.document().unwrap();
            document.set_onkeydown(Some(closure.as_ref().unchecked_ref()));

            move || {
                document.set_onkeydown(None);
                closure.forget();
            }
        });
    }

    // Game loop
    {
        let game = game.clone();
        let speed = game_state.speed;
        use_effect_with(speed, move |speed| {
            let game = game.clone();
            let handle = Interval::new(*speed, move || {
                let mut game_mut = (*game).clone();
                game_mut.update();
                game.set(game_mut);
            });

            move || drop(handle)
        });
    }

    // Render game
    let grid_size_px = GRID_SIZE * CELL_SIZE;
    let fps = 1000 / game_state.speed;

    html! {
        <div class="container mt-4">
            <h1 class="text-center mb-4">{"Snake Game (Rust + Yew)"}</h1>
            <div class="row justify-content-center">
                <div class="col-md-6">
                    <div class="card">
                        <div class="card-header">
                            <div class="d-flex justify-content-between">
                                <span>{"Score: "}{game_state.score}</span>
                                <span>{"Speed: "}{fps}{" FPS"}</span>
                                <span>
                                    if game_state.game_over {
                                        <span class="text-danger">{"GAME OVER"}</span>
                                    } else {
                                        <span class="text-success">{"PLAYING"}</span>
                                    }
                                </span>
                            </div>
                        </div>
                        <div class="card-body p-0">
                            <svg
                                width={format!("{}px", grid_size_px)}
                                height={format!("{}px", grid_size_px)}
                                style="display: block; margin: 0 auto; background-color: #f8f9fa;"
                            >
                                // Draw grid
                                {for (0..GRID_SIZE).flat_map(|x| {
                                    (0..GRID_SIZE).map(move |y| {
                                        html! {
                                            <rect
                                                x={format!("{}", x * CELL_SIZE)}
                                                y={format!("{}", y * CELL_SIZE)}
                                                width={format!("{}", CELL_SIZE)}
                                                height={format!("{}", CELL_SIZE)}
                                                fill="#e9ecef"
                                                stroke="#dee2e6"
                                                stroke-width="1"
                                            />
                                        }
                                    })
                                })}

                                // Draw snake
                                {for game_state.snake.body.iter().enumerate().map(|(i, segment)| {
                                    let is_head = i == 0;
                                    let color = if is_head { "#0d6efd" } else { "#198754" };
                                    html! {
                                        <rect
                                            x={format!("{}", segment.x * CELL_SIZE)}
                                            y={format!("{}", segment.y * CELL_SIZE)}
                                            width={format!("{}", CELL_SIZE)}
                                            height={format!("{}", CELL_SIZE)}
                                            fill={color}
                                            stroke="#0a58ca"
                                            stroke-width="2"
                                            rx="4"
                                        />
                                    }
                                })}

                                // Draw food
                                <circle
                                    cx={format!("{}", game_state.food.position.x * CELL_SIZE + CELL_SIZE / 2)}
                                    cy={format!("{}", game_state.food.position.y * CELL_SIZE + CELL_SIZE / 2)}
                                    r={format!("{}", CELL_SIZE / 2 - 2)}
                                    fill="#dc3545"
                                    stroke="#b02a37"
                                    stroke-width="2"
                                />
                            </svg>
                        </div>
                        <div class="card-footer">
                            <div class="text-center">
                                <p class="mb-2">
                                    {"Use "}<strong>{"Arrow Keys"}</strong>{" or "}<strong>{"WASD"}</strong>{" to control the snake"}
                                </p>
                                if game_state.game_over {
                                    <div>
                                        <p class="text-danger mb-2">{"Game Over! Final Score: "}{game_state.score}</p>
                                        <button
                                            class="btn btn-primary"
                                            onclick={Callback::from(move |_| {
                                                game.set(Game::new());
                                            })}
                                        >
                                            {"Restart Game"}
                                        </button>
                                    </div>
                                }
                            </div>
                        </div>
                    </div>
                </div>
            </div>
            <div class="row justify-content-center mt-4">
                <div class="col-md-6">
                    <div class="alert alert-info">
                        <h5 class="alert-heading">{"How to Play"}</h5>
                        <ul class="mb-0">
                            <li>{"Control the snake to eat the red food"}</li>
                            <li>{"Each food gives you 10 points"}</li>
                            <li>{"Avoid hitting yourself"}</li>
                            <li>{"The snake wraps around the edges"}</li>
                            <li>{"Speed increases every 50 points"}</li>
                            <li>{"Press Space to restart when game over"}</li>
                        </ul>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[function_component]
fn App() -> Html {
    let game = use_state(Game::new);

    html! {
        <>
            <GameComponent {game} />
        </>
    }
}

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    console_error_panic_hook::set_once();
    yew::Renderer::<App>::new().render();
}
