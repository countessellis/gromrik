#![cfg(feature = "cli")]

use crossbeam_channel::{unbounded,Receiver};

use crate::chat::*;
use crate::config::*;
use crate::defaults::*;
use crate::splash::*;
use crate::version::*;

///////////// CLI

#[derive(Clone)]
pub(crate) struct CLI {
  pub(crate) config: Config,
  pub(crate) chat: Chat,
  pub(crate) recv: Receiver<StreamEvent>,
}

impl CLI {
  pub(crate) fn new(config: &Config) -> CLI {
    println!("{}",splash());
    println!("{}",version());
    let (send, recv) = unbounded::<StreamEvent>();
    let mut chat: Chat = Chat::new(&config,send);
    if !config.scene.is_empty() {
      chat.set_scene(&config.scene);
    } else if !config.persona.scene.is_empty() {
      chat.set_scene(&config.persona.scene);
    }
    CLI {
     config: config.clone(),
     chat:   chat,
     recv:   recv,
    }
  }

  pub(crate) fn run(&mut self) {
    println!("
-----------------------------------
  {} AI. Type 'exit' to quit.
-----------------------------------
",self.config.persona.name);
    println!("\n{}  {}:\n\n  {}",self.config.persona.emoji,self.config.persona.name,self.config.persona.greeting);
    loop {
      let indent = "  ";
      let max_width = 80;
      println!("\n{} You:\n",HUMAN_EMOJI);
      print!("{}",indent);
      std::io::Write::flush(&mut std::io::stdout()).ok();
      let mut input = String::new();
      if let Err(err) = std::io::stdin().read_line(&mut input) {
        log::error!("Failed to get user's message: {}", err);
        println!("\n{}  {}:\nI can't even hear you!\n",self.config.persona.emoji,self.config.persona.name);
        continue;
      }
      let input = input.trim().to_string();
      if input.eq_ignore_ascii_case("exit") {
        break;
      }
      if input.is_empty() {
        continue;
      }
      if let Err(err) = self.chat.chat(&input) {
        log::error!("Engine error: {}", err);
        println!("\n{}  {}:\nBah! Leave me alone!\n",self.config.persona.emoji,self.config.persona.name);
        continue;
      }
      println!("\n{}  {}:\n",self.config.persona.emoji,self.config.persona.name);
      print!("{}", indent);
      std::io::Write::flush(&mut std::io::stdout()).ok();
      let mut complete_answer = String::new();
      let mut current_column = indent.len();
      while let Ok(event) = self.recv.recv() {
        match event {
          StreamEvent::Token(token) => {
            complete_answer.push_str(&token);
            for ch in token.chars() {
              if ch == '\n' {
                print!("\n{}", indent);
                current_column = indent.len();
              } else {
                if ch.is_whitespace() && current_column >= max_width {
                  print!("\n{}", indent);
                  current_column = indent.len();
                } else {
                  print!("{}", ch);
                  current_column += 1;
                }
              }
            }
            std::io::Write::flush(&mut std::io::stdout()).ok();
          }
          StreamEvent::Finished => break,
        }
      }
      if !complete_answer.is_empty() {
        println!();
        self.chat.history.push(Message {
          role: "assistant".into(),
          content: complete_answer,
        });
      } else {
        log::error!("Failed to reach Ollama. Check your connection!");
        self.chat.history.push(Message {
          role: "assistant".into(),
          content: self.config.persona.dismissal.clone(),
        });
        println!("{}{}",indent,self.config.persona.dismissal);
      }
    }
    println!("\n{}  {}:\n\n  {}\n",self.config.persona.emoji,self.config.persona.name,self.config.persona.dismissal);

  }
}
