use orch_application::flow::use_cases::answer_agent_question::{
    AnswerAgentQuestionHandler, AnswerAgentQuestionQuery,
};
use orch_application::flow::use_cases::list_agent_questions::{
    ListAgentQuestionsHandler, ListAgentQuestionsQuery,
};
use orch_application::shared::ports::PortError;
use orch_bootstrap::OrchRuntime;
use orch_contracts::flow::AgentQuestionDto;

pub async fn run(rt: &OrchRuntime, command: super::QuestionsCommands) {
    match command {
        super::QuestionsCommands::List { project, card, json } => {
            let handler = ListAgentQuestionsHandler::new(rt.agent_questions());
            match handler
                .handle(ListAgentQuestionsQuery { project_id: project, card_id: card })
                .await
            {
                Ok(out) => {
                    if json {
                        let dtos: Vec<AgentQuestionDto> =
                            out.questions.into_iter().map(AgentQuestionDto::from).collect();
                        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
                    } else {
                        for question in out.questions {
                            println!(
                                "{} card={} status={} blocking={}",
                                question.id().as_str(),
                                question.card_id().as_str(),
                                question.status().as_str(),
                                question.blocking()
                            );
                        }
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::QuestionsCommands::Answer { project, question, answer, json } => {
            let handler = AnswerAgentQuestionHandler::new(rt.agent_questions(), rt.clock());
            match handler
                .handle(AnswerAgentQuestionQuery {
                    project_id: project,
                    question_id: question,
                    answer,
                })
                .await
            {
                Ok(out) => {
                    if json {
                        let dto = AgentQuestionDto::from(out.question);
                        println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
                    } else {
                        println!("{}", out.question.status().as_str());
                    }
                }
                Err(err) => fail(err),
            }
        }
    }
}

fn fail(err: PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
