use iced::font;
use iced::widget::{
    center_x, center_y, column, container, row, scrollable, slider, table, text, tooltip,
};
use iced::{Center, Element, Font, Left};
use chrono::DateTime;

use crate::log_reader::{Command};

pub struct Table {
    // events: Vec<Event>,
    padding: (f32, f32),
    separator: (f32, f32),
    // params: Vec<Parameter>
    commands: Vec<Command>
}

#[derive(Debug, Clone)]
pub enum Message {
    ShowCmdsInfo(Vec<Command>),
    PaddingChanged(f32, f32),
    SeparatorChanged(f32, f32),
}

impl Table {
    pub fn new() -> Self {
        Self {
            // events: Event::list(),
            padding: (10.0, 5.0),
            separator: (1.0, 1.0),
            commands: vec![]
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::PaddingChanged(x, y) => self.padding = (x, y),
            Message::SeparatorChanged(x, y) => self.separator = (x, y),
            Message::ShowCmdsInfo(cmds ) => self.commands = cmds
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let bold = |header| {
            text(header).font(Font {
                weight: font::Weight::Bold,
                ..Font::DEFAULT
            })
        };

        let table = {
            let columns = [
                table::column(bold("Time"), |cmd: &Command|  {

                    text!("{}", DateTime::from_timestamp_micros(cmd.time_us as i64).unwrap_or_default().format("%H:%M:%S"))
                }).align_x(Left).align_y(Center),
                table::column(bold("TS"), |cmd: &Command| text!("{}", cmd.target_system)).align_x(Left).align_y(Center),
                table::column(bold("TC"), |cmd: &Command| text!("{}", cmd.target_comp)).align_x(Left).align_y(Center),
                table::column(bold("SS"), |cmd: &Command| text!("{}", cmd.source_system)).align_x(Left).align_y(Center),
                table::column(bold("SC"), |cmd: &Command| text!("{}", cmd.source_comp)).align_x(Left).align_y(Center),
                table::column(bold("Fr"), |cmd: &Command| text!("{}", cmd.frame)).align_x(Left).align_y(Center),
                table::column(bold("Cmd"), |cmd: &Command| text!("{}", cmd.cmd)).align_x(Left).align_y(Center),
                table::column(bold("P1"), |cmd: &Command| text!("{}", cmd.p1)).align_x(Left).align_y(Center),
                table::column(bold("P2"), |cmd: &Command| text!("{}", cmd.p2)).align_x(Left).align_y(Center),
                table::column(bold("P3"), |cmd: &Command| text!("{}", cmd.p3)).align_x(Left).align_y(Center),
                table::column(bold("P4"), |cmd: &Command| text!("{}", cmd.p4)).align_x(Left).align_y(Center),
                table::column(bold("X"), |cmd: &Command| text!("{}", cmd.x)).align_x(Left).align_y(Center),
                table::column(bold("Y"), |cmd: &Command| text!("{}", cmd.y)).align_x(Left).align_y(Center),
                table::column(bold("Z"), |cmd: &Command| text!("{}", cmd.z)).align_x(Left).align_y(Center),
                table::column(bold("Res"), |cmd: &Command| text!("{}", cmd.res)).align_x(Left).align_y(Center),
                table::column(bold("WL"), |cmd: &Command| text!("{}", cmd.wl)).align_x(Left).align_y(Center),
            ];
            table(columns, &self.commands)
                .padding_x(self.padding.0)
                .padding_y(self.padding.1)
                .separator_x(self.separator.0)
                .separator_y(self.separator.1)
        };

        let controls = {
            let labeled_slider =
                |label,
                 range: std::ops::RangeInclusive<f32>,
                 (x, y),
                 on_change: fn(f32, f32) -> Message| {
                    row![
                        text(label).font(Font::MONOSPACE).size(14).width(100),
                        tooltip(
                            slider(range.clone(), x, move |x| on_change(x, y)),
                            text!("{x:.0}px").font(Font::MONOSPACE).size(10),
                            tooltip::Position::Left
                        ),
                        tooltip(
                            slider(range, y, move |y| on_change(x, y)),
                            text!("{y:.0}px").font(Font::MONOSPACE).size(10),
                            tooltip::Position::Right
                        ),
                    ]
                    .spacing(10)
                    .align_y(Center)
                };

            column![
                labeled_slider("Padding", 0.0..=30.0, self.padding, Message::PaddingChanged),
                labeled_slider(
                    "Separator",
                    0.0..=5.0,
                    self.separator,
                    Message::SeparatorChanged
                )
            ]
            .spacing(10)
            .width(400)
        };

        column![
            center_y(scrollable(center_x(table)).spacing(10)).padding(10),
            center_x(controls).padding(10).style(container::dark)
        ]
        .into()
    }
}
