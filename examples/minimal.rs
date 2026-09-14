use iced::{
    Task, Widget,
    widget::{Button, Container, Slider, Text, column, row},
};
use iced_video_player::{Video, VideoPlayer};
use std::time::Duration;

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view).run()
}

#[derive(Clone, Debug)]
enum Message {
    TogglePause,
    ToggleLoop,
    Seek(f64),
    Sub(Option<String>),
    SeekRelease,
    EndOfStream,
    NewFrame,
}

struct App {
    video: Video,
    position: f64,
    dragging: bool,
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        (Self::new(), Task::none())
    }

    fn new() -> Self {
        let video = Video::new(
            &url::Url::from_file_path(
                std::path::PathBuf::from(file!())
                    .parent()
                    .unwrap()
                    .join("../assets/test.mp4")
                    .canonicalize()
                    .unwrap(),
            )
            .unwrap(),
        )
        .unwrap();

        App {
            video,
            position: 0.0,
            dragging: false,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePause => {
                self.video.set_paused(!self.video.paused());
            }
            Message::ToggleLoop => {
                self.video.set_looping(!self.video.looping());
            }
            Message::Seek(secs) => {
                self.dragging = true;
                self.video.set_paused(true);
                self.position = secs;
            }
            Message::SeekRelease => {
                self.dragging = false;
                self.video
                    .seek(Duration::from_secs_f64(self.position), false)
                    .expect("seek");
                self.video.set_paused(false);
            }
            Message::EndOfStream => {
                println!("end of stream");
            }
            Message::NewFrame => {
                if !self.dragging {
                    self.position = self.video.position().as_secs_f64();
                }
            }
            Message::Sub(sub) => {
                println!("{sub:?}");
            }
        }

        Task::none()
    }

    fn view(&self) -> impl Widget<Message> {
        let player = Container::new(
            VideoPlayer::new(&self.video)
                .width(iced::Length::Fill)
                .height(iced::Length::Fill)
                .content_fit(iced::ContentFit::Contain)
                .on_subtitle_text(Message::Sub)
                .on_end_of_stream(Message::EndOfStream)
                .on_new_frame(Message::NewFrame),
        )
        .align_x(iced::Alignment::Center)
        .align_y(iced::Alignment::Center)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill);

        let progress = Container::new(
            Slider::new(
                0.0..=self.video.duration().as_secs_f64(),
                self.position,
                Message::Seek,
            )
            .step(0.1)
            .on_release(Message::SeekRelease),
        )
        .padding(iced::Padding::new(5.0).left(10.0).right(10.0));

        let controls = {
            let play = Button::new(Text::new(if self.video.paused() {
                "Play"
            } else {
                "Pause"
            }))
            .width(80.0)
            .on_press(Message::TogglePause);
            let lp = Button::new(Text::new(if self.video.looping() {
                "Disable Loop"
            } else {
                "Enable Loop"
            }))
            .width(120.0)
            .on_press(Message::ToggleLoop);

            let time = Text::new(format!(
                "{}:{:02}s / {}:{:02}s",
                self.position as u64 / 60,
                self.position as u64 % 60,
                self.video.duration().as_secs() / 60,
                self.video.duration().as_secs() % 60,
            ))
            .width(iced::Length::Fill)
            .align_x(iced::alignment::Horizontal::Right);

            row!(play, lp, time)
                .spacing(5)
                .align_y(iced::alignment::Vertical::Center)
                .padding(iced::Padding::new(10.0).top(0.0))
        };

        column!(player, progress, controls)
    }
}
