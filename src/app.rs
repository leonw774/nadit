use core::default::Default;
use std::fmt::{Debug};
use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    // buffer::{Buffer},
    layout::{Alignment, Constraint, Layout, Position, Rect, Size, Offset},
    style::{Stylize, Color},
    text::{Line, Text},
    widgets::{Paragraph, Block, Borders, BorderType, Wrap},
    DefaultTerminal,
    Frame,
};

#[derive(Default, Debug)]
struct TypeWriter {
    texts: String,
    camera_pos: Position,
    cursor_pos: Position,
}

impl TypeWriter {
    pub fn to_text_area(&self) -> Paragraph<'_> {
        Paragraph::new(self.texts.as_str())
            .left_aligned()
            .scroll((self.camera_pos.y, self.camera_pos.x))
            .block(Block::new())
    }

    pub fn to_line_numbers(&self) -> Paragraph<'_> {
        let lines = ((self.camera_pos.y + 1)..(self.cursor_pos.y + 2))
            .map(|n| Line::from(n.to_string()))
            .collect::<Vec<Line>>();
        let block = Block::new()
            .fg(Color::Green);
        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: true })
            .right_aligned()
            .block(block)
    }

    pub fn handle_camera(&mut self, area_size: Size) {
        let cursor_relative_pos = self.get_cursor_relative_pos();
        if cursor_relative_pos.x < 0 {
            self.camera_pos.x -= area_size.width;
        }
        else if cursor_relative_pos.x >= area_size.width as i32 {
            self.camera_pos.x += area_size.width;
        }
        if cursor_relative_pos.y < 0 {
            self.camera_pos.y -= area_size.height / 2;
        }
        else if cursor_relative_pos.y >= area_size.height as i32 {
            self.camera_pos.y += area_size.height / 2;
        }
    }

    pub fn handle_insert(&mut self, ch: char) {
        self.texts.push(ch);
        if ch == '\n' {
            self.cursor_pos.x = 0;
            self.cursor_pos.y += 1;
        } else {   
            self.cursor_pos.x += 1;
        }
    }

    pub fn handle_delete(&mut self) {
        if let Some(ch) = self.texts.pop() {
            if ch == '\n' {
                self.cursor_pos.x = self.texts
                    .rfind('\n')
                    .map_or(
                        self.texts.len(), 
                        |x| self.texts.len() - x - 1
                    )
                    .min(u16::MAX as usize) as u16;
                self.cursor_pos.y -= 1;
            } else {
                self.cursor_pos.x -= 1;
            }
        }
    }

    pub fn get_cursor_relative_pos(&self) -> Offset {
        let mut offset = Offset::default();
        offset.x = self.cursor_pos.x as i32 - self.camera_pos.x as i32;
        offset.y = self.cursor_pos.y as i32 - self.camera_pos.y as i32;
        offset
    }
}

// the app root

#[derive(Default, Debug)]
pub struct App {
    is_exit: bool,
    typewriter: TypeWriter,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.is_exit {
            terminal.draw(|frame| {
                self.handle_camera(frame.area());
                self.draw(frame)
            })?;
            self.handle_event()?;
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.is_exit = true;
    }

    fn get_line_number_area_width(&self) -> u16 {
        u16::max(
            2,
            ((self.typewriter.cursor_pos.y + 1) as f64) .log10() as u16 + 1
        )
    }

    pub fn draw(&self, frame: &mut Frame) {
        let outer_layout = Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints(vec![
                Constraint::Length(1), // title
                Constraint::Min(1), // edit area
                Constraint::Length(2) // instructions
            ])
            .margin(0)
            .split(frame.area());
        let inner_layout = Layout::default()
            .direction(ratatui::layout::Direction::Horizontal)
            .constraints(vec![
                Constraint::Max(self.get_line_number_area_width()),
                Constraint::Min(1),
            ])
            .margin(0)
            .spacing(1)
            .split(outer_layout[1]);

        // render title
        let title = Line::from(" Tutorial Type Writer ".bold());
        frame.render_widget(
            Block::new()
            .title(title)
            .title_alignment(Alignment::Center)
            .borders(Borders::TOP)
            .border_type(BorderType::Double),
            outer_layout[0]
        );

        // render status bar
        let instructions = Line::from(vec![
            " ".into(),
            "Quit ".into(),
            "<Esc> ".bold(),
            " ".into(),
            "Save ".into(),
            "<^S> ".bold(),
            " ".into(),
        ]);
        let status = format!(
            " View: Ln {} Col {} | File: Ln {} Col {} ",
            self.typewriter.camera_pos.x, self.typewriter.camera_pos.y,
            self.typewriter.cursor_pos.x, self.typewriter.cursor_pos.y
        );
        let status_block = Block::new()
            .title_bottom(instructions)
            .bg(Color::DarkGray);
        frame.render_widget(
            Paragraph::new(status.gray())
                .right_aligned()
                .block(status_block),
            outer_layout[2]
        );

        // render line numbers
        frame.render_widget(
            &self.typewriter.to_line_numbers(),
            inner_layout[0]
        );

        // render text area
        frame.render_widget(
            &self.typewriter.to_text_area(),
            inner_layout[1]
        );

        // render cursor
        let text_area_pos = inner_layout[1].as_position();
        let cursor_relative_pos = self.typewriter.get_cursor_relative_pos();
        frame.set_cursor_position(
            Position::new(
                i32::max(0, cursor_relative_pos.x) as u16 + text_area_pos.x,
                i32::max(0, cursor_relative_pos.y) as u16 + text_area_pos.y
            )
        );
    }

    pub fn handle_event(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) => {
                if key_event.kind == KeyEventKind::Press {
                    self.handle_key_event(key_event)
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc => self.exit(),
            KeyCode::Char(ch) => self.typewriter.handle_insert(ch),
            KeyCode::Enter => self.typewriter.handle_insert('\n'),
            KeyCode::Tab => self.typewriter.handle_insert('\t'),
            KeyCode::Backspace => self.typewriter.handle_delete(),
            KeyCode::Delete => self.typewriter.handle_delete(),
            _ => {}
        }
    }

    fn handle_camera(&mut self, frame_area: Rect) {
        let frame_size = frame_area.as_size();
        let text_area_size = Size::new(
            frame_size.width - self.get_line_number_area_width(),
            frame_size.height - 3
        );
        self.typewriter.handle_camera(text_area_size);
    }
}
