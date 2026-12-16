use iced::{
    Element, Length, Task,
    widget::{button, center, column, container, mouse_area, opaque, row, scrollable, stack, text},
};
use iced_plot::{
    Color, LineStyle, MarkerStyle, PlotRenderStrategy, PlotUiMessage, PlotWidget,
    PlotWidgetBuilder, Series, VLine,
};
use std::path::PathBuf;

use crate::log_reader::{LogInfo, MessageFormat};

mod commands_table;
mod log_reader;
mod params_table;
mod text_msgs_table;

// const MSGS_COLUMN_WIDTH_PX: f32 = 250.0;

#[derive(Debug, Clone)]
enum Widget {
    Plot,
    ParametersTable,
    CommandsTable,
    TextMsgsTable,
}

struct ArdupilotLogParserApp {
    log_info: LogInfo,
    plot_widget: PlotWidget,
    params_table: params_table::Table,
    cmds_table: commands_table::Table,
    text_msgs_table: text_msgs_table::Table,
    show_modal: bool,
    current_widget: Widget,
}

#[derive(Debug, Clone)]
enum Message {
    OpenFileDialog,
    ParseLog(Box<std::path::PathBuf>),
    LogParsed(Result<LogInfo, String>),
    PlotRenderStrategyChanged(PlotRenderStrategy),
    ShowMsgPlot(u8),
    PlotMsg(PlotUiMessage),
    ParamsTableMsg(params_table::Message),
    CmdsTableMsg(commands_table::Message),
    TextMsgsTableMsg(text_msgs_table::Message),
    ShowModal(bool),
    SwitchWidget(Widget),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<String>>();
    let mut log_file_path = None;
    if args.len() > 1 {
        log_file_path = Some(PathBuf::from(args[1].to_owned()));
    }

    iced::application(
        move || ArdupilotLogParserApp::new(log_file_path.clone()),
        ArdupilotLogParserApp::update,
        ArdupilotLogParserApp::view,
    )
    .run()?;

    Ok(())
}

impl ArdupilotLogParserApp {
    fn new(log_file_path: Option<PathBuf>) -> (Self, Task<Message>) {
        let plot_widget = PlotWidgetBuilder::new()
            .with_highlight_on_hover(true)
            .with_hover_highlight_provider(|_context, point| {
                if point.marker_style.is_none() {
                    point.marker_style = Some(MarkerStyle::circle(3.0));
                }
                Some(format!(
                    // "Index: {}\nX: {:.2}\nY: {:.2}",
                    // context.point_index, point.x, point.y
                    "time: {:.2}s\nv: {:.2}",
                    point.x, point.y
                ))
            })
            .with_pick_highlight_provider(|ctx, point| {
                if point.marker_style.is_none() {
                    point.marker_style = Some(MarkerStyle::triangle(6.0));
                }
                point.mask_padding = None;
                point.resize_marker(1.5);
                point.color = Color::from_rgb(1.0, 0.0, 0.0);
                Some(format!(
                    "Index: {}\nX: {:.2}\nY: {:.2}\n(Selected)",
                    ctx.point_index, point.x, point.y
                ))
            })
            .with_cursor_overlay(true)
            .with_cursor_provider(|x, y| format!("Your cursor is at: X: {x:.2}, Y: {y:.2}"))
            .with_y_label("Value")
            .with_x_label("Time since start")
            .with_x_tick_formatter(|tick| format!("{:.1}s", tick.value))
            .with_tick_label_size(12.0)
            .with_axis_label_size(18.0)
            .with_crosshairs(true)
            .build()
            .unwrap();

        let params_table = params_table::Table::new();
        let cmds_table = commands_table::Table::new();
        let text_msgs_table = text_msgs_table::Table::new();

        (
            Self {
                log_info: Default::default(),
                plot_widget,
                params_table,
                cmds_table,
                text_msgs_table,
                show_modal: false,
                current_widget: Widget::Plot,
            },
            match log_file_path {
                Some(file_path) => Task::batch([
                    Task::done(Message::ParseLog(Box::new(file_path))),
                    iced::system::information().map(|information| {
                        Message::PlotRenderStrategyChanged(
                            PlotRenderStrategy::from_graphics_backend(
                                &information.graphics_backend,
                            ),
                        )
                    }),
                ]),
                None => Task::none(),
            },
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFileDialog => {
                let choosen_file = rfd::FileDialog::new()
                    .add_filter("bin", &["bin", "BIN"])
                    .pick_file();
                if let Some(file) = choosen_file {
                    Task::done(Message::ParseLog(Box::new(file)))
                } else {
                    Task::none()
                }
            }
            Message::ParseLog(log_file_path) => Task::perform(
                async move { log_reader::read_log(&log_file_path).map_err(|err| format!("{err}")) },
                Message::LogParsed,
            ),
            Message::LogParsed(res) => {
                match res {
                    Ok(log_info) => {
                        self.log_info = log_info;
                        // let json = serde_json::to_string(&msgs).unwrap();
                        // let mut json_file = std::fs::File::create("out.json").unwrap();
                        // json_file.write_all(json.as_bytes());
                        self.params_table
                            .update(params_table::Message::ShowParamsInfo(
                                // FIXME: remove clone()
                                self.log_info.params.clone(),
                            ));
                        self.cmds_table
                            .update(commands_table::Message::ShowCmdsInfo(
                                self.log_info.commands.clone(),
                            ));
                        self.text_msgs_table
                            .update(text_msgs_table::Message::ShowMsgsInfo(
                                self.log_info.text_msgs.clone(),
                            ));
                    }
                    Err(err_msg) => eprintln!("{err_msg}"),
                }
                Task::none()
            }
            Message::PlotRenderStrategyChanged(strategy) => {
                self.plot_widget.set_render_strategy(strategy);
                Task::none()
            }
            Message::ShowMsgPlot(msg_id) => {
                let msg_format_maybe = self.log_info.formats.get(&msg_id);
                let msg_values_maybe = self.log_info.msgs.get(&msg_id);
                if let (Some(msg_format), Some(msg_values)) = (msg_format_maybe, msg_values_maybe) {
                    println!("{:#?}", msg_format);
                    // println!("{:#?}", msg_values);

                    let time_field_index_maybe =
                        msg_format.labels.iter().position(|label| label == "TimeUS");

                    // println!("Format: {:?}", msg_format);

                    self.plot_widget
                        .series_ids()
                        .iter()
                        .for_each(|shape_id| self.plot_widget.remove_series(shape_id).unwrap());

                    self.plot_widget
                        .vlines_ids()
                        .iter()
                        .for_each(|shape_id| self.plot_widget.remove_vline(shape_id).unwrap());

                    for arm in &self.log_info.arm_events {
                        self.plot_widget.add_vline(
                            VLine::new((arm.time_us / 1_000_000) as f64)
                                .with_label(match arm.state {
                                    1 => "arm",
                                    0 => "disarm",
                                    _ => "",
                                })
                                .with_color(Color::from_rgb(0.9, 0.3, 0.3))
                                .with_width(2.0)
                                .with_style(LineStyle::solid()),
                        );
                    }

                    for (field_index, field_name) in msg_format.labels.iter().enumerate() {
                        if let Some(time_field_index) = time_field_index_maybe
                            && time_field_index != field_index
                        {
                            let r = rand::random_range(0.0..1.0);
                            let g = rand::random_range(0.0..1.0);
                            let b = rand::random_range(0.0..1.0);

                            let series = Series::line_only(
                                msg_values
                                    .iter()
                                    .map(|fields| {
                                        [
                                            fields[time_field_index].to_f64().unwrap_or(0.0) / 1e6,
                                            fields[field_index].to_f64().unwrap_or(0.0),
                                        ]
                                    })
                                    .collect(),
                                LineStyle::solid().with_pixel_width(2.0),
                            )
                            // let series = Series::new(
                            // msg_values
                            //     .iter()
                            //     .map(|fields| {
                            //         [
                            //             fields[time_field_index].to_f64().unwrap_or(0.0) / 1e6,
                            //             fields[field_index].to_f64().unwrap_or(0.0),
                            //         ]
                            //     })
                            //     .collect(),
                            //     MarkerStyle::circle(3.0), LineStyle::solid().with_width(2.0))
                            .with_label(format!("{} {}", msg_format.name, field_name))
                            .with_color(Color::from_rgb(r, g, b));
                            match self.plot_widget.add_series(series) {
                                Ok(_) => {}
                                Err(msg) => {
                                    eprintln!("Series error: {:#?}", msg);
                                }
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::PlotMsg(plot_msg) => {
                self.plot_widget.update(plot_msg);
                Task::none()
            }
            Message::ParamsTableMsg(params_table_msg) => {
                self.params_table.update(params_table_msg);
                Task::none()
            }
            Message::CmdsTableMsg(cmds_table_msg) => {
                self.cmds_table.update(cmds_table_msg);
                Task::none()
            }
            Message::TextMsgsTableMsg(text_msgs_table_msg) => {
                self.text_msgs_table.update(text_msgs_table_msg);
                Task::none()
            }
            Message::ShowModal(show) => {
                self.show_modal = show;
                Task::none()
            }
            Message::SwitchWidget(widget) => {
                self.current_widget = widget;
                Task::none()
            }
        }
    }

    fn view(&'_ self) -> Element<'_, Message> {
        let column = {
            let mut sorted_msg_formats = self
                .log_info
                .formats
                .iter()
                .collect::<Vec<(&u8, &MessageFormat)>>();
            sorted_msg_formats.sort_by(|(_, msg_format1), (_, msg_format2)| {
                msg_format1.name.cmp(&msg_format2.name)
            });
            column(
                sorted_msg_formats
                    .iter()
                    .map(|(msg_id, msg_format)| {
                        button(text(msg_format.name.as_str())).on_press(
                            /*Message::ShowModal(true),*/
                            Message::ShowMsgPlot(**msg_id),
                        )
                    })
                    .map(Element::from),
            )
            .spacing(5)
        };

        let signup = container(
            column![
                text("Sign Up").size(24),
                column![button(text("Submit")),].spacing(10)
            ]
            .spacing(20),
        )
        .width(300)
        .padding(10)
        .style(container::rounded_box);

        let buttons = row![
            button("Choose file").on_press(Message::OpenFileDialog),
            button("Plot").on_press(Message::SwitchWidget(Widget::Plot)),
            button("Parameters").on_press(Message::SwitchWidget(Widget::ParametersTable)),
            button("Commands").on_press(Message::SwitchWidget(Widget::CommandsTable)),
            button("Text messages").on_press(Message::SwitchWidget(Widget::TextMsgsTable))
        ]
        .spacing(5);

        let content = column![
            buttons,
            container(match self.current_widget {
                Widget::Plot => row![
                    scrollable(column)
                        // .width(Length::Fixed(MSGS_COLUMN_WIDTH_PX))
                        .spacing(5),
                    self.plot_widget.view().map(Message::PlotMsg)
                ]
                .spacing(5)
                .width(Length::Fill)
                .into(),
                Widget::ParametersTable => self.params_table.view().map(Message::ParamsTableMsg),
                Widget::CommandsTable => self.cmds_table.view().map(Message::CmdsTableMsg),
                Widget::TextMsgsTable => self.text_msgs_table.view().map(Message::TextMsgsTableMsg),
            })
            .width(Length::Fill),
        ]
        .spacing(5);

        if self.show_modal {
            modal(content, signup, Message::ShowModal(false))
        } else {
            content.into()
        }
    }
}

fn modal<'a, Message>(
    base: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
    on_blur: Message,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    stack![
        base.into(),
        opaque(
            mouse_area(center(opaque(content)).style(|_theme| {
                container::Style {
                    background: Some(
                        Color {
                            a: 0.8,
                            ..Color::BLACK
                        }
                        .into(),
                    ),
                    ..container::Style::default()
                }
            }))
            .on_press(on_blur)
        )
    ]
    .into()
}
