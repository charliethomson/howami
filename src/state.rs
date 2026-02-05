use std::{fmt::Debug, isize, path::PathBuf, time::Duration};

use chrono::Local;
use color_eyre::owo_colors::OwoColorize;
use crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph},
};

use crate::{
    field::{FieldMeta, FieldValue, Fields},
    util::apply_shit,
};

pub struct State {
    fields: Fields,
    debug: String,
    active_field: usize,

    frame_counter: u32,
    pub quit_requested: bool,
    prefer_vim: bool,
}
impl State {
    pub fn new() -> color_eyre::Result<Self> {
        let fields = Fields::load_or_create()?;
        Ok(Self {
            fields,
            prefer_vim: false,
            debug: String::new(),
            active_field: 0,
            frame_counter: 0,
            quit_requested: false,
        })
    }
    fn vertical(&mut self, direction: i32) {
        let min = 0;
        let max = Fields::LEN;
        let deny_indices = self
            .fields
            .fields()
            .enumerate()
            .flat_map(|(i, f)| if f.is_static() { Some(i) } else { None })
            .collect::<Vec<_>>();

        let step = if direction == 0 { 1 } else { direction };
        let mut next_index = self.active_field;

        loop {
            let last_index = next_index;
            next_index = apply_shit(next_index, step, min, max);
            if last_index == next_index {
                break;
            }

            if !deny_indices.contains(&next_index) {
                self.active_field = next_index;
                break;
            }
        }
    }

    fn horizontal(&mut self, direction: isize) {
        let field = self.fields.fields_mut().nth(self.active_field);
        if let Some(field) = field {
            field.modify(direction);
        }
    }

    pub fn update(&mut self) -> color_eyre::Result<()> {
        if crossterm::event::poll(Duration::from_micros(1))? {
            match crossterm::event::read()? {
                Event::Key(key) => match key.code {
                    // Exit on q
                    KeyCode::Char('q') | KeyCode::Char('Q') => {
                        self.quit_requested = true;
                        self.fields.store()?;
                    }

                    // Exit on ctrl+d or ctrl+c
                    KeyCode::Char('c')
                    | KeyCode::Char('C')
                    | KeyCode::Char('d')
                    | KeyCode::Char('D')
                        if key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        self.quit_requested = true;
                        self.fields.store()?;
                    }

                    KeyCode::Char('w') | KeyCode::Char('W') => self.fields.store()?,
                    KeyCode::Char('j') | KeyCode::Char('J') | KeyCode::Down => {
                        self.prefer_vim = !matches!(key.code, KeyCode::Down);
                        self.vertical(1);
                    }
                    KeyCode::PageUp => {
                        self.horizontal(10);
                    }
                    KeyCode::PageDown => {
                        self.horizontal(-10);
                    }
                    KeyCode::Char('k')
                    | KeyCode::Char('K')
                    | KeyCode::Up
                    | KeyCode::Char(' ')
                    | KeyCode::Enter => {
                        self.prefer_vim =
                            !matches!(key.code, KeyCode::Up | KeyCode::Char(' ') | KeyCode::Enter);
                        self.vertical(-1);
                    }
                    KeyCode::Char('l') | KeyCode::Char('L') | KeyCode::Right => {
                        self.prefer_vim = !matches!(key.code, KeyCode::Right);
                        self.horizontal(1);
                    }
                    KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Left => {
                        self.prefer_vim = !matches!(key.code, KeyCode::Left);
                        self.horizontal(-1);
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        if self
            .fields
            .fields()
            .nth(self.active_field)
            .map(|field| field.is_static())
            .unwrap_or_default()
        {
            self.vertical(0);
        }

        self.frame_counter += 1;

        self.debug = format!("fc={}; ai={}", self.frame_counter, self.active_field);

        Ok(())
    }

    pub fn render(&self, frame: &mut Frame) {
        let layout = Layout::new(
            Direction::Vertical,
            [Constraint::Fill(1), Constraint::Length(1)],
        )
        .split(frame.area().inner(Margin::new(4, 1)));

        render_fields(
            frame,
            layout[0],
            &self.fields,
            self.fields.id_from_index(self.active_field),
        );

        render_controls(frame, layout[1], self.prefer_vim);

        // frame.render_widget(self.debug.clone(), layout[1]);
    }
}

fn render_controls(frame: &mut Frame, area: Rect, show_vim: bool) {
    let label = if show_vim {
        "q/w/k/j/h/l"
    } else {
        "q/w/↑/↓/←/→"
    };
    let label = Paragraph::new(label).style(Style::default().fg(Color::White));
    frame.render_widget(label, area);
}

fn render_fields(
    frame: &mut Frame,
    area: Rect,
    fields: &Fields,
    active_field: Option<&'static str>,
) {
    enum RenderRow<'a> {
        Blank,
        Group { label: &'static str },
        Field { field: &'a FieldMeta, active: bool },
    }

    let rows = fields
        .groups()
        .into_iter()
        .enumerate()
        .flat_map(|(i, (label, fields))| {
            let group_header = if i == 0 {
                vec![RenderRow::Group { label }].into_iter()
            } else {
                vec![RenderRow::Blank, RenderRow::Group { label }].into_iter()
            };

            group_header.chain(fields.into_iter().map(|field| {
                RenderRow::Field {
                    field,
                    active: active_field
                        .map(|active_id| active_id == field.id)
                        .unwrap_or_default(),
                }
            }))
        })
        .collect::<Vec<_>>();

    let active_row = rows
        .iter()
        .position(|row| matches!(row, RenderRow::Field { active: true, .. }));

    // Try to keep active_row < 2/3 of the way down the screen
    let scroll_offset = active_row
        .map(|row| row.saturating_sub(area.height as usize * 2 / 3))
        .unwrap_or(0);

    let gap = 1;

    let rows = rows
        .into_iter()
        .skip(scroll_offset)
        .take(area.height as usize - gap)
        .collect::<Vec<_>>();

    let layout = Layout::new(
        Direction::Vertical,
        std::iter::repeat(Constraint::Length(1)).take(rows.len()),
    )
    .split(area);

    let mut row_index = 0;

    for row in rows {
        match row {
            RenderRow::Blank => {}
            RenderRow::Group { label } => {
                frame.render_widget(format!("[{label}]"), layout[row_index])
            }
            RenderRow::Field { field, active } => {
                render_field(frame, layout[row_index], field, active)
            }
        }
        row_index += 1;
    }
}

fn render_field_value(value: &FieldValue) -> impl Widget {
    match value {
        FieldValue::Bool(value) => {
            if *value {
                "yes".green().into()
            } else {
                "no".red().into()
            }
        }
        FieldValue::Int { value, .. } => value.to_string().gray().into(),
        FieldValue::Mood { value: Some(value) } => {
            let lit = *value;
            let unlit = 5 - lit;
            Line::from(vec![
                "★".repeat(lit).yellow(),
                "☆".repeat(unlit).dark_gray(),
            ])
        }
        FieldValue::Optional(Some(value), _) => render_field_value(value),
        FieldValue::Mood { value: None } | FieldValue::Optional(None, _) => {
            "_".to_string().dark_gray().into()
        }
        FieldValue::Static(value) => value.clone().gray().into(),
    }
}

fn render_field(frame: &mut Frame, area: Rect, field: &FieldMeta, active: bool) {
    let layout = Layout::new(
        Direction::Horizontal,
        [
            Constraint::Length(field.label.len().min(area.width as usize / 2) as u16),
            Constraint::Length(3),
            Constraint::Fill(1),
        ],
    )
    .split(area);

    let active_style = Style::default().fg(Color::White).underlined();
    let inactive_style = Style::default().fg(Color::White);
    let style = if active { active_style } else { inactive_style };

    let label = Paragraph::new(format!("{}", field.label)).style(style);
    let value = render_field_value(&field.value);

    frame.render_widget(label, layout[0]);
    frame.render_widget(" = ", layout[1]);
    frame.render_widget(value, layout[2]);
}
