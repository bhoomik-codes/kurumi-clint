use std::sync::{Arc, Mutex};
use crate::services::database::DatabaseService;
use crate::services::ollama::OllamaService;
use crate::models::message::Message;
use crate::models::conversation::Conversation;
use crate::{AppWindow, ChatMessage};
use slint::ComponentHandle;
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_stream::StreamExt;

pub fn register_chat_callbacks(ui: &AppWindow, db: Arc<Mutex<DatabaseService>>, ollama: Arc<OllamaService>) {
    let ui_weak = ui.as_weak();
    
    let conv_id = {
        let db_lock = db.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let conv = Conversation {
            id: id.clone(),
            title: "New Chat".to_string(),
            created_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
            updated_at: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
            pinned: false,
        };
        db_lock.create_conversation(&conv).ok();
        id
    };

    let chat_history = Arc::new(Mutex::new(Vec::new()));

    ui.on_send_message(move |text, model| {
        let text = text.to_string();
        let model = model.to_string();
        if text.trim().is_empty() { return; }

        let ui_weak = ui_weak.clone();
        let db_clone = db.clone();
        let ollama_clone = ollama.clone();
        let conv_id = conv_id.clone();
        let chat_history_clone = chat_history.clone();

        tokio::spawn(async move {
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
            
            let user_msg = Message {
                id: Uuid::new_v4().to_string(),
                conversation_id: conv_id.clone(),
                role: "user".to_string(),
                content: text.clone(),
                timestamp,
                model: None,
                context: None,
            };

            {
                let db_lock = db_clone.lock().unwrap();
                db_lock.insert_message(&user_msg).ok();
            }

            {
                let mut hist = chat_history_clone.lock().unwrap();
                hist.push(("user".to_string(), text.clone()));
                hist.push(("assistant".to_string(), "".to_string()));
                
                let ui_msgs: Vec<ChatMessage> = hist.iter().map(|(r, c)| {
                    ChatMessage {
                        role: slint::SharedString::from(r),
                        content: slint::SharedString::from(c),
                    }
                }).collect();

                let ui_weak = ui_weak.clone();
                slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_weak.upgrade() {
                        let model = std::rc::Rc::new(slint::VecModel::from(ui_msgs));
                        ui.set_chat_messages(model.into());
                    }
                }).unwrap();
            }

            let mut messages = Vec::new();
            {
                let db_lock = db_clone.lock().unwrap();
                if let Ok(past_messages) = db_lock.get_messages_for_conversation(&conv_id) {
                    messages = past_messages;
                } else {
                    messages.push(user_msg.clone());
                }
            }
            
            let stream_res = ollama_clone.chat_stream(&model, messages).await;
            
            let mut assistant_content = String::new();
            
            if let Ok(mut stream) = stream_res {
                while let Some(chunk) = stream.next().await {
                    if let Ok(text) = chunk {
                        assistant_content.push_str(&text);
                        
                        let mut hist = chat_history_clone.lock().unwrap();
                        let last_idx = hist.len() - 1;
                        hist[last_idx].1 = assistant_content.clone();

                        let ui_msgs: Vec<ChatMessage> = hist.iter().map(|(r, c)| {
                            ChatMessage {
                                role: slint::SharedString::from(r),
                                content: slint::SharedString::from(c),
                            }
                        }).collect();

                        let ui_weak = ui_weak.clone();
                        slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui_weak.upgrade() {
                                let model = std::rc::Rc::new(slint::VecModel::from(ui_msgs));
                                ui.set_chat_messages(model.into());
                            }
                        }).unwrap();
                    }
                }
            } else {
                assistant_content = "Error connecting to Ollama.".to_string();
                let mut hist = chat_history_clone.lock().unwrap();
                let last_idx = hist.len() - 1;
                hist[last_idx].1 = assistant_content.clone();

                let ui_msgs: Vec<ChatMessage> = hist.iter().map(|(r, c)| {
                    ChatMessage {
                        role: slint::SharedString::from(r),
                        content: slint::SharedString::from(c),
                    }
                }).collect();

                let ui_weak = ui_weak.clone();
                slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_weak.upgrade() {
                        let model = std::rc::Rc::new(slint::VecModel::from(ui_msgs));
                        ui.set_chat_messages(model.into());
                    }
                }).unwrap();
            }

            let assistant_msg = Message {
                id: Uuid::new_v4().to_string(),
                conversation_id: conv_id.clone(),
                role: "assistant".to_string(),
                content: assistant_content,
                timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
                model: Some(model),
                context: None,
            };

            {
                let db_lock = db_clone.lock().unwrap();
                db_lock.insert_message(&assistant_msg).ok();
            }
        });
    });
}
