use orch_application::notifications::use_cases::{
    ListAttentionFeedQuery, ListPushSubscriptionsHandler, ListPushSubscriptionsQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::notifications::{AttentionItemDto, PushSubscriptionDto};

use super::notifications_cli::NotificationsCommands;

pub async fn run(rt: &OrchRuntime, command: NotificationsCommands) {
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
        NotificationsCommands::Subscriptions { json } => {
            let handler = ListPushSubscriptionsHandler::new(rt.push_subscriptions());
            match handler.handle(ListPushSubscriptionsQuery).await {
                Ok(out) => {
                    let dtos: Vec<PushSubscriptionDto> =
                        out.subscriptions.into_iter().map(Into::into).collect();
                    if json {
                        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
                    } else {
                        for sub in dtos {
                            println!("{} {}", sub.id, sub.endpoint);
                        }
                    }
                }
                Err(err) => fail(err),
            }
        }
    }
}

fn fail(err: orch_application::shared::ports::PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
