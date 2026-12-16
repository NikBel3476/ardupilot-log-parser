use iced::{
    Center, Element, Font, Left, font, Length,
    widget::{
        center_x, center_y, checkbox, column, container, row, scrollable, slider, table, text,
        text_input, tooltip,
    },
};

use crate::log_reader::Parameter;

pub struct Table {
    padding: (f32, f32),
    separator: (f32, f32),
    params: Vec<Parameter>,
    filter: String,
    filter_case_sensitive: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    ShowParamsInfo(Vec<Parameter>),
    PaddingChanged(f32, f32),
    SeparatorChanged(f32, f32),
    FilterChanged(String),
    FilterCaseSensitiveChanged(bool),
}

impl Table {
    pub fn new() -> Self {
        Self {
            padding: (10.0, 5.0),
            separator: (1.0, 1.0),
            params: vec![],
            filter: String::new(),
            filter_case_sensitive: false,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::PaddingChanged(x, y) => self.padding = (x, y),
            Message::SeparatorChanged(x, y) => self.separator = (x, y),
            Message::ShowParamsInfo(params) => self.params = params,
            Message::FilterChanged(filter) => self.filter = filter,
            Message::FilterCaseSensitiveChanged(case_sensitive) => {
                self.filter_case_sensitive = case_sensitive
            }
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
                table::column(bold("Name"), |param: &Parameter| text(param.name.as_str()))
                    .align_x(Left)
                    .align_y(Center),
                table::column(bold("Value"), |param: &Parameter| text!("{}", param.value))
                    .align_x(Left)
                    .align_y(Center),
                table::column(bold("Default value"), |param: &Parameter| {
                    text!("{}", param.default_value)
                })
                .align_x(Left)
                .align_y(Center),
            ];
            table(columns, 
                self.params.iter().filter(|param| {
                    match self.filter_case_sensitive {
                        true => param.name.contains(self.filter.as_str()),
                        false => param.name.to_lowercase().contains(self.filter.to_lowercase().as_str())
                    }
                })
            )
                .padding_x(self.padding.0)
                .padding_y(self.padding.1)
                .separator_x(self.separator.0)
                .separator_y(self.separator.1)
        };

        let filter = row![
            text_input("Filter", &self.filter)
                .on_input(Message::FilterChanged)
                .width(Length::Fixed(200.0)),
            checkbox(self.filter_case_sensitive)
                .label("Case sensitive")
                .on_toggle(Message::FilterCaseSensitiveChanged)
        ];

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
            center_x(filter).padding(10),
            center_x(controls).padding(10).style(container::dark)
        ]
        .into()
    }
}
