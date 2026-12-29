//! Prompt for the next turn of a conversation.

use super::agent_session_message::AgentSessionMessage;
use super::agent_session_message_role::AgentSessionMessageRole;
use super::message_attachment::MessageAttachment;

/// Messages that the CLI does not know travel with the new one.
///
/// Whole messages are dropped from the oldest once `max_chars` is reached; the newest always
/// stays. A conversation with a single message is sent as written.
#[must_use]
pub fn session_turn_prompt(messages: &[AgentSessionMessage], max_chars: usize) -> String {
    let Some((latest, earlier)) = messages.split_last() else {
        return String::new();
    };
    // What the app asked for is not a part of what was said.
    let mut aside = false;
    let said = |message: &&AgentSessionMessage| match message.role() {
        AgentSessionMessageRole::SumUp | AgentSessionMessageRole::HandOff => false,
        AgentSessionMessageRole::Learn | AgentSessionMessageRole::Merge => {
            aside = true;
            false
        }
        AgentSessionMessageRole::Assistant => !std::mem::take(&mut aside),
        AgentSessionMessageRole::User | AgentSessionMessageRole::System => {
            aside = false;
            true
        }
    };
    let earlier: Vec<_> = earlier.iter().filter(said).collect();
    if earlier.is_empty() {
        return latest.content().to_owned();
    }
    let mut budget = max_chars.saturating_sub(latest.content().chars().count());
    let kept = earlier
        .iter()
        .rev()
        .take_while(|message| {
            let size = message.content().chars().count();
            let fits = size <= budget;
            budget = budget.saturating_sub(size);
            fits
        })
        .count();
    let omitted = earlier.len() - kept;
    let history = earlier[omitted..]
        .iter()
        .map(|message| {
            let names: Vec<_> =
                message.attachments().iter().map(MessageAttachment::label).collect();
            let attached = if names.is_empty() {
                String::new()
            } else {
                format!("\n(attached then: {})", names.join(", "))
            };
            format!("[{}]\n{}{attached}", message.role().as_str(), message.content())
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    format!(
        "<conversation omitted_messages=\"{omitted}\">\n{history}\n</conversation>\n\n{}",
        latest.content()
    )
}

#[cfg(test)]
mod tests {
    use super::session_turn_prompt;
    use crate::{AgentSessionMessage, AgentSessionMessageRole};

    fn conversation(contents: &[&str]) -> Vec<AgentSessionMessage> {
        let roles = [AgentSessionMessageRole::User, AgentSessionMessageRole::Assistant];
        contents
            .iter()
            .zip(roles.into_iter().cycle())
            .map(|(content, role)| AgentSessionMessage::new(role, *content, 1).expect("message"))
            .collect()
    }

    #[test]
    fn the_first_message_goes_as_written() {
        assert_eq!(session_turn_prompt(&conversation(&["hi"]), 100), "hi");
    }

    #[test]
    fn later_turns_carry_the_conversation() {
        let prompt = session_turn_prompt(&conversation(&["my name is Ana", "ok", "my name?"]), 100);
        assert_eq!(
            prompt,
            "<conversation omitted_messages=\"0\">\n[user]\nmy name is Ana\n\n[assistant]\nok\n\
             </conversation>\n\nmy name?"
        );
    }

    #[test]
    fn what_was_learned_is_not_a_part_of_what_was_said() {
        use AgentSessionMessageRole::{Assistant, Learn, User};
        let all = [(User, "a"), (Assistant, "b"), (Learn, "?"), (Assistant, "[]"), (User, "c")];
        let all = all.map(|(role, text)| AgentSessionMessage::new(role, text, 1).expect("message"));
        let prompt = session_turn_prompt(&all, 100);
        assert!(prompt.contains("[assistant]\nb\n</conversation>"), "{prompt}");
    }

    #[test]
    fn the_oldest_messages_go_first_when_it_is_too_long() {
        let prompt = session_turn_prompt(&conversation(&["ááááááááá", "bbbb", "latest"]), 12);
        assert!(prompt.contains("omitted_messages=\"1\""));
        assert!(!prompt.contains('á'));
        assert!(prompt.contains("bbbb"));
        assert!(prompt.ends_with("latest"));
    }
}
