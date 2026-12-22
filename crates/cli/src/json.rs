use serde_json::Value;
use wipecheck_core::Message;
use wipecheck_core::model::ScanReport;

fn to_text(message: &Option<Message>) -> Value {
    message.as_ref().map(Message::to_string).into()
}

/// The window translates messages itself, but scripts need plain text.
pub fn to_json(report: &ScanReport) -> serde_json::Result<String> {
    let mut json = serde_json::to_value(report)?;
    for (index, item) in report.items.iter().enumerate() {
        let shown = &mut json["items"][index];
        shown["title"] = item.title.to_string().into();
        shown["reason"] = item.reason.to_string().into();
        shown["detail"] = to_text(&item.detail);
        shown["manualStep"] = to_text(&item.manual_step);
    }
    for (index, problem) in report.problems.iter().enumerate() {
        json["problems"][index]["message"] = problem.message.to_string().into();
    }
    serde_json::to_string_pretty(&json)
}
