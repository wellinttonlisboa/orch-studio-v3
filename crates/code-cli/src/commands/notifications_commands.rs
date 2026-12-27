use application::notifications::use_cases::ListAttentionFeedQuery;
use bootstrap::Runtime;
use contracts::notifications::AttentionItemDto;

use super::notifications_cli::NotificationsCommands;

use crate::texts::fail;

pub async fn run(rt: &Runtime, command: NotificationsCommands) {
    match command {
        NotificationsCommands::Attention { json } => {
            let handler = rt.list_attention_feed_handler();
            match handler.handle(ListAttentionFeedQuery).await {
                Ok(out) => {
                    let dtos: Vec<AttentionItemDto> =
                        out.items.into_iter().map(Into::into).collect();
                    if json {
                        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
                    } else {
                        for item in dtos {
                            println!("[{}] {}", item.kind, item.title);
                        }
                    }
                }
                Err(err) => fail(err),
            }
        }
    }
}
