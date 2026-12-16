use std::{
    collections::{HashMap, hash_map},
    io::Read,
    option::Option,
    path::Path,
};

const HEAD1: u8 = 0xA3;
const HEAD2: u8 = 0x95;
const MSG_ID_FMT: u8 = 0x80;
// const MSG_ID_PARAM: u8 = 0x20;

// const PARAM_MSG_NAME: &str = "PARM";

#[derive(Debug, Clone)]
pub enum FormatType {
    /// a
    Int16Len32(Box<Vec<i16>>),
    /// b
    Int8(i8),
    /// B
    Uint8(u8),
    /// h
    Int16(i16),
    /// H
    Uint16(u16),
    /// i
    Int32(i32),
    /// I
    Uint32(u32),
    /// f
    Float(f32),
    /// d
    Double(f64),
    /// n
    CharLen4(Box<[u8; 4]>),
    /// N
    CharLen16(Box<[u8; 16]>),
    /// Z
    CharLen64(Box<[u8; 64]>),
    /// **Legacy** c : int16_t * 100
    Int16Mul100(i16),
    /// **Legacy** C : uint16_t * 100
    Uint16Mul100(u16),
    /// **Legacy** e : int32_t * 100
    Int32Mul100(i32),
    /// **Legacy** E : uint32_t * 100
    Uint32Mul100(u32),
    /// L
    Int32LatLon(i32),
    /// M
    Uint8FlightMode(u8),
    /// q
    Int64(i64),
    /// Q
    Uint64(u64),
}

impl FormatType {
    pub fn to_f64(&self) -> Option<f64> {
        match self {
            FormatType::Uint8(n) => Some((*n).into()),
            FormatType::Int16Len32(_) => None,
            FormatType::Int8(n) => Some((*n).into()),
            FormatType::Int16(n) => Some((*n).into()),
            FormatType::Uint16(n) => Some((*n).into()),
            FormatType::Int32(n) => Some((*n).into()),
            FormatType::Uint32(n) => Some((*n).into()),
            FormatType::Float(n) => Some((*n).into()),
            FormatType::Double(n) => Some(*n),
            FormatType::CharLen4(_) => None,
            FormatType::CharLen16(_) => None,
            FormatType::CharLen64(_) => None,
            FormatType::Int16Mul100(n) => Some((*n / 100).into()),
            FormatType::Uint16Mul100(n) => Some((*n / 100).into()),
            FormatType::Int32Mul100(n) => Some((*n / 100).into()),
            FormatType::Uint32Mul100(n) => Some((*n / 100).into()),
            FormatType::Int32LatLon(n) => Some((*n).into()),
            FormatType::Uint8FlightMode(n) => Some((*n).into()),
            FormatType::Int64(n) => Some((*n) as f64),
            FormatType::Uint64(n) => Some(*n as f64),
        }
    }
}

enum ReadState {
    AwaitHead,
    AwaitAttribute,
    ParseMessage,
}

#[derive(Debug, Clone)]
pub struct MessageFormat {
    pub length: u8,
    pub id: u8,
    pub name: String,
    pub format: Vec<char>,
    pub labels: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct Parameter {
    pub name: String,
    pub value: f32,
    pub default_value: f32,
}

#[derive(Debug, Clone)]
pub struct Command {
    pub time_us: u64,
    pub target_system: u32,
    pub target_comp: u8,
    pub source_system: u32,
    pub source_comp: u8,
    pub frame: u8,
    pub cmd: u16,
    pub p1: f32,
    pub p2: f32,
    pub p3: f32,
    pub p4: f32,
    pub x: i32,
    pub y: i32,
    pub z: f32,
    pub res: u8,
    pub wl: u8,
}

#[derive(Debug, Default, Clone)]
pub struct TextMsg {
    pub time_us: u64,
    pub text: String,
}

impl Default for Command {
    fn default() -> Self {
        Command {
            time_us: 0,
            target_system: 0,
            target_comp: 0,
            source_system: 0,
            source_comp: 0,
            frame: 0,
            cmd: 0,
            p1: 0.0,
            p2: 0.0,
            p3: 0.0,
            p4: 0.0,
            x: 0,
            y: 0,
            z: 0.0,
            res: 0,
            wl: 0,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct ARM {
    pub time_us: u64,
    pub state: u8,
    pub checks: u32,
    pub forced: u8,
    pub method: u8,
}

#[derive(Debug, Default, Clone)]
pub struct LogInfo {
    pub formats: HashMap<u8, MessageFormat>,
    pub msgs: HashMap<u8, Vec<Vec<FormatType>>>,
    pub params: Vec<Parameter>,
    pub commands: Vec<Command>,
    pub text_msgs: Vec<TextMsg>,
    pub arm_events: Vec<ARM>,
}

// FMT msg
// Type: '128',
// length: '89',
// Name: 'FMT',
// Format: 'BBnNZ',
// Columns: ['Type', 'Length', 'Name' , 'Format', 'Columns']

pub fn read_log(log_file_path: &Path) -> Result<LogInfo, std::io::Error> {
    let log_file = std::fs::File::open(log_file_path)?;
    let mut reader = std::io::BufReader::new(log_file);

    let mut head = [0u8; 3];
    let mut msg_formats = HashMap::new();
    let mut messages = HashMap::new();
    let mut params: Vec<Parameter> = vec![];
    let mut commands: Vec<Command> = vec![];
    let mut arm_events: Vec<ARM> = vec![];

    let mut msg_id_param: Option<u8> = None;
    let mut msg_id_mavc: Option<u8> = None;
    let mut msg_id_text_msg: Option<u8> = None;
    let mut msg_id_unit: Option<u8> = None;
    let mut msg_id_format_unit: Option<u8> = None;
    let mut msg_id_mult: Option<u8> = None;
    let mut msg_id_arm: Option<u8> = None;

    while reader.read_exact(&mut head).is_ok() {
        let [head1, head2, msg_id] = head;
        if head1 != HEAD1 || head2 != HEAD2 {
            // println!("Bad header: {:02X} {:02X}", head1, head2);
            reader.seek_relative(-(head.len() as i64 - 1)).unwrap();
            continue;
        }

        if msg_id == MSG_ID_FMT {
            let mut msg_header = [0u8; 2];
            if reader.read_exact(&mut msg_header).is_err() {
                break;
            }
            let [msg_id_fmt, msg_len] = msg_header;
            // println!("Found fmt for {msg_id_fmt}");
            match msg_formats.entry(msg_id_fmt) {
                hash_map::Entry::Vacant(fmt_entry) => {
                    const NAME_OFFSET: usize = 0;
                    const NAME_LEN: usize = 4;
                    const FORMAT_OFFSET: usize = NAME_LEN;
                    const FORMAT_LEN: usize = 16;
                    const LABELS_OFFSET: usize = NAME_LEN + FORMAT_LEN;
                    const LABELS_LEN: usize = 64;
                    let mut fmt_msg_body = [0; NAME_LEN + FORMAT_LEN + LABELS_LEN];
                    if reader.read_exact(&mut fmt_msg_body).is_err() {
                        break;
                    }
                    let name = &fmt_msg_body[NAME_OFFSET..(NAME_OFFSET + NAME_LEN)];
                    let format = &fmt_msg_body[FORMAT_OFFSET..(FORMAT_OFFSET + FORMAT_LEN)];
                    let labels = &fmt_msg_body[LABELS_OFFSET..(LABELS_OFFSET + LABELS_LEN)];
                    let mut labels_list = std::str::from_utf8(labels)
                        .unwrap()
                        .split(',')
                        .map(|s| s.to_string())
                        .collect::<Vec<String>>();
                    let last_index = labels_list.len() - 1;
                    labels_list[last_index] = labels_list
                        .last()
                        .unwrap()
                        .trim_end_matches('\0')
                        .to_string();
                    let name = std::str::from_utf8(name)
                        .unwrap()
                        .trim_end_matches('\0')
                        .to_string();
                    match name.as_str() {
                        "PARM" => {
                            msg_id_param = Some(msg_id_fmt);
                        }
                        "MAVC" => {
                            msg_id_mavc = Some(msg_id_fmt);
                        }
                        "MSG" => {
                            msg_id_text_msg = Some(msg_id_fmt);
                        }
                        "UNIT" => {
                            msg_id_unit = Some(msg_id_fmt);
                        }
                        "FMTU" => {
                            msg_id_format_unit = Some(msg_id_fmt);
                        }
                        "MULT" => {
                            msg_id_mult = Some(msg_id_fmt);
                        }
                        "ARM" => {
                            msg_id_arm = Some(msg_id_fmt);
                        }
                        _ => {}
                    }
                    fmt_entry.insert(MessageFormat {
                        id: msg_id_fmt,
                        length: msg_len,
                        name,
                        format: std::str::from_utf8(format)
                            .unwrap()
                            .trim_end_matches('\0')
                            .chars()
                            .collect(),
                        labels: labels_list,
                    });
                    messages.insert(msg_id_fmt, Vec::new());
                }
                hash_map::Entry::Occupied(e) => {
                    println!(
                        "FMT for msg {msg_id_fmt} already met. msg len: {}, len from msg: {msg_len}",
                        e.get().length
                    );
                }
            }
            continue;
        } else if let (
            hash_map::Entry::Occupied(fmt_entry),
            hash_map::Entry::Occupied(mut msg_entry),
        ) = (msg_formats.entry(msg_id), messages.entry(msg_id))
        {
            let mut msg_fields = vec![];
            for format_char in &fmt_entry.get().format {
                let field = match format_char {
                    'a' => {
                        let mut buf = [0u8; 2 * 32];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        unsafe {
                            FormatType::Int16Len32(Box::from(
                                (buf.align_to::<i16>().1)
                                    .iter()
                                    .map(|num| num.to_be())
                                    .collect::<Vec<i16>>(),
                            ))
                        }
                    }
                    'b' => {
                        let mut buf = [0u8; 1];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int8(i8::from_le_bytes(buf))
                    }
                    'B' => {
                        let mut buf = [0u8; 1];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint8(u8::from_le_bytes(buf))
                    }
                    'h' => {
                        let mut buf = [0u8; 2];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int16(i16::from_le_bytes(buf))
                    }
                    'H' => {
                        let mut buf = [0u8; 2];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint16(u16::from_le_bytes(buf))
                    }
                    'i' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int32(i32::from_le_bytes(buf))
                    }
                    'I' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint32(u32::from_le_bytes(buf))
                    }
                    'f' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Float(f32::from_le_bytes(buf))
                    }
                    'd' => {
                        let mut buf = [0u8; 8];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Double(f64::from_le_bytes(buf))
                    }
                    'n' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::CharLen4(Box::from(buf))
                    }
                    'N' => {
                        let mut buf = [0u8; 16];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::CharLen16(Box::from(buf))
                    }
                    'Z' => {
                        let mut buf = [0u8; 64];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::CharLen64(Box::from(buf))
                    }
                    'c' => {
                        let mut buf = [0u8; 2];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int16Mul100(i16::from_le_bytes(buf))
                    }
                    'C' => {
                        let mut buf = [0u8; 2];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint16Mul100(u16::from_le_bytes(buf))
                    }
                    'e' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int32Mul100(i32::from_le_bytes(buf))
                    }
                    'E' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint32Mul100(u32::from_le_bytes(buf))
                    }
                    'L' => {
                        let mut buf = [0u8; 4];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int32LatLon(i32::from_le_bytes(buf))
                    }
                    'M' => {
                        let mut buf = [0u8; 1];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint8FlightMode(u8::from_le_bytes(buf))
                    }
                    'q' => {
                        let mut buf = [0u8; 8];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Int64(i64::from_le_bytes(buf))
                    }
                    'Q' => {
                        let mut buf = [0u8; 8];
                        if reader.read_exact(&mut buf).is_err() {
                            break;
                        }
                        FormatType::Uint64(u64::from_le_bytes(buf))
                    }
                    char => {
                        println!("{:#?}", fmt_entry);
                        todo!("Undefined format type: `{char}`");
                    }
                };
                msg_fields.push(field);
            }
            msg_entry.get_mut().push(msg_fields);
        }
    }

    println!("Param id: {:#?}", msg_id_param);
    println!("Cmd id: {:#?}", msg_id_mavc);
    println!("Unit id: {:#?}", msg_id_unit);
    println!("Format unit id: {:#?}", msg_id_format_unit);
    println!("Mult id: {:#?}", msg_id_mult);
    println!("ARM id: {:#?}", msg_id_arm);

    if let Some(msg_param_id) = msg_id_param {
        let msg_format = &msg_formats[&msg_param_id];
        for msg in &messages[&msg_param_id] {
            let mut param = Parameter::default();
            for (i, label) in msg_format.labels.iter().enumerate() {
                match label.as_str() {
                    "Name" => {
                        if let Some(FormatType::CharLen16(name)) = msg.get(i) {
                            param.name = String::from_utf8(name.to_vec()).unwrap_or_default();
                        }
                    }
                    "Value" => {
                        if let Some(FormatType::Float(value)) = msg.get(i) {
                            param.value = *value;
                        }
                    }
                    "Default" => {
                        if let Some(FormatType::Float(default_value)) = msg.get(i) {
                            param.default_value = *default_value;
                        }
                    }
                    &_ => {}
                }
            }
            params.push(param);
        }
    }

    if let Some(msg_mavc_id) = msg_id_mavc {
        let msg_format = &msg_formats[&msg_mavc_id];
        for msg in &messages[&msg_mavc_id] {
            let mut cmd = Command::default();
            for (i, label) in msg_format.labels.iter().enumerate() {
                match label.as_str() {
                    "TimeUS" => {
                        if let Some(FormatType::Uint64(time_us)) = msg.get(i) {
                            cmd.time_us = *time_us;
                        }
                    }
                    "TS" => {
                        if let Some(FormatType::Uint32(target_system)) = msg.get(i) {
                            cmd.target_system = *target_system;
                        }
                    }
                    "TC" => {
                        if let Some(FormatType::Uint8(target_comp)) = msg.get(i) {
                            cmd.target_comp = *target_comp;
                        }
                    }
                    "SS" => {
                        if let Some(FormatType::Uint32(source_system)) = msg.get(i) {
                            cmd.source_system = *source_system;
                        }
                    }
                    "SC" => {
                        if let Some(FormatType::Uint8(source_comp)) = msg.get(i) {
                            cmd.source_comp = *source_comp;
                        }
                    }
                    "Fr" => {
                        if let Some(FormatType::Uint8(frame)) = msg.get(i) {
                            cmd.frame = *frame;
                        }
                    }
                    "Cmd" => {
                        if let Some(FormatType::Uint16(command)) = msg.get(i) {
                            cmd.cmd = *command;
                        }
                    }
                    "P1" => {
                        if let Some(FormatType::Float(param)) = msg.get(i) {
                            cmd.p1 = *param;
                        }
                    }
                    "P2" => {
                        if let Some(FormatType::Float(param)) = msg.get(i) {
                            cmd.p2 = *param;
                        }
                    }
                    "P3" => {
                        if let Some(FormatType::Float(param)) = msg.get(i) {
                            cmd.p3 = *param;
                        }
                    }
                    "P4" => {
                        if let Some(FormatType::Float(param)) = msg.get(i) {
                            cmd.p4 = *param;
                        }
                    }
                    "X" => {
                        if let Some(FormatType::Int32(x)) = msg.get(i) {
                            cmd.x = *x;
                        }
                    }
                    "Y" => {
                        if let Some(FormatType::Int32(y)) = msg.get(i) {
                            cmd.y = *y;
                        }
                    }
                    "Z" => {
                        if let Some(FormatType::Float(z)) = msg.get(i) {
                            cmd.z = *z;
                        }
                    }
                    "Res" => {
                        if let Some(FormatType::Uint8(res)) = msg.get(i) {
                            cmd.res = *res;
                        }
                    }
                    "WL" => {
                        if let Some(FormatType::Uint8(wl)) = msg.get(i) {
                            cmd.wl = *wl;
                        }
                    }
                    &_ => {}
                }
            }
            commands.push(cmd);
        }
    }

    let mut text_msgs = vec![];
    if let Some(msg_text_msg_id) = msg_id_text_msg {
        let msg_format = &msg_formats[&msg_text_msg_id];
        for msg in &messages[&msg_text_msg_id] {
            let mut text_msg = TextMsg::default();
            for (i, label) in msg_format.labels.iter().enumerate() {
                match label.as_str() {
                    "TimeUS" => {
                        if let Some(FormatType::Uint64(time_us)) = msg.get(i) {
                            text_msg.time_us = *time_us;
                        }
                    }
                    "Message" => {
                        if let Some(FormatType::CharLen64(text)) = msg.get(i) {
                            text_msg.text =
                                std::str::from_utf8(&**text).unwrap_or_default().to_string();
                        }
                    }
                    &_ => {}
                }
            }
            text_msgs.push(text_msg);
        }
    }

    if let Some(msg_arm_id) = msg_id_arm {
        let msg_format = &msg_formats[&msg_arm_id];
        for msg in &messages[&msg_arm_id] {
            let mut arm_event = ARM::default();
            for (i, label) in msg_format.labels.iter().enumerate() {
                match label.as_str() {
                    "TimeUS" => {
                        if let Some(FormatType::Uint64(time_us)) = msg.get(i) {
                            arm_event.time_us = *time_us;
                        }
                    }
                    "ArmState" => {
                        if let Some(FormatType::Uint8(state)) = msg.get(i) {
                            arm_event.state = *state;
                        }
                    }
                    "ArmChecks" => {
                        if let Some(FormatType::Uint32(checks)) = msg.get(i) {
                            arm_event.checks = *checks;
                        }
                    }
                    "Forced" => {
                        if let Some(FormatType::Uint8(forced)) = msg.get(i) {
                            arm_event.forced = *forced;
                        }
                    }
                    "Method" => {
                        if let Some(FormatType::Uint8(method)) = msg.get(i) {
                            arm_event.method = *method;
                        }
                    }
                    &_ => {}
                }
            }
            arm_events.push(arm_event);
        }
    }

    Ok(LogInfo {
        formats: msg_formats,
        msgs: messages,
        params,
        commands,
        text_msgs,
        arm_events,
    })
}
