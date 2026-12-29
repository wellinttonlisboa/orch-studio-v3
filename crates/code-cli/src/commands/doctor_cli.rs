use application::doctor::use_cases::run_doctor::RunDoctorQuery;
use bootstrap::Runtime;
use contracts::doctor::DoctorReportDto;

use crate::texts::fail;

pub async fn run(runtime: &Runtime, project: Option<String>, json: bool) {
    let query = RunDoctorQuery { project_id: project, look_again: true };
    match runtime.doctor().handle(query).await {
        Ok(out) => {
            let dto = DoctorReportDto::from(out);
            let body = if json {
                serde_json::to_string(&dto).unwrap_or_default()
            } else {
                serde_json::to_string_pretty(&dto).unwrap_or_default()
            };
            println!("{body}");
        }
        Err(err) => {
            fail(err);
        }
    }
}
