//! Builds the XML request for Trafikverket.
use crate::{NK, NR};

pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Filter on operator. Verified against the real API: the operator name (e.g. "Mälartåg") is in
/// ProductInformation.Description (InformationOwner is the company, "Mälardalstrafik AB").
/// Everything operator specific is kept in this one function.
fn operator_filter(operator: &str) -> String {
    let op = xml_escape(operator);
    format!("<EQ name=\"ProductInformation.Description\" value=\"{op}\"/>")
}

const ANNOUNCEMENT_FIELDS: [&str; 12] = [
    "AdvertisedTrainIdent",
    "ActivityType",
    "LocationSignature",
    "AdvertisedTimeAtLocation",
    "EstimatedTimeAtLocation",
    "EstimatedTimeIsPreliminary",
    "TimeAtLocation",
    "Canceled",
    "Deleted",
    "Deviation",
    "ScheduledDepartureDateTime",
    "ModifiedTime",
];

const MESSAGE_FIELDS: [&str; 6] = [
    "Id",
    "LocationCode",
    "StartDateTime",
    "EndDateTime",
    "FreeText",
    "Deleted",
];

pub fn build_request(api_key: &str, operator: &str, backfill: bool) -> String {
    let lookback = if backfill { "-4.00:00:00" } else { "-12:00:00" };
    let key = xml_escape(api_key);
    let inc_a: String = ANNOUNCEMENT_FIELDS
        .iter()
        .map(|f| format!("<INCLUDE>{f}</INCLUDE>"))
        .collect();
    let inc_m: String = MESSAGE_FIELDS
        .iter()
        .map(|f| format!("<INCLUDE>{f}</INCLUDE>"))
        .collect();
    let op = operator_filter(operator);
    format!(
        "<REQUEST><LOGIN authenticationkey=\"{key}\"/>\
<QUERY objecttype=\"TrainAnnouncement\" namespace=\"rail.trafficinfo\" schemaversion=\"1.9\" orderby=\"AdvertisedTimeAtLocation\">\
<FILTER><AND><EQ name=\"Deleted\" value=\"false\"/>\
<IN name=\"LocationSignature\" value=\"{NK},{NR}\"/>\
<IN name=\"ActivityType\" value=\"Avgang,Ankomst\"/>\
{op}\
<GT name=\"AdvertisedTimeAtLocation\" value=\"$dateadd({lookback})\"/>\
<LT name=\"AdvertisedTimeAtLocation\" value=\"$dateadd(1.00:00:00)\"/>\
</AND></FILTER>{inc_a}</QUERY>\
<QUERY objecttype=\"TrainStationMessage\" schemaversion=\"1.0\">\
<FILTER><IN name=\"LocationCode\" value=\"{NK},{NR}\"/></FILTER>\
{inc_m}</QUERY></REQUEST>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_contains_blocks_and_escapes_key() {
        let x = build_request("a\"b<c&d", "Mälartåg", false);
        assert!(x.contains(r#"<EQ name="Deleted" value="false"/>"#));
        assert_eq!(x.matches("<INCLUDE>Deleted</INCLUDE>").count(), 2);
        assert!(x.contains("authenticationkey=\"a&quot;b&lt;c&amp;d\""));
        assert!(x.contains("objecttype=\"TrainAnnouncement\""));
        assert!(x.contains("schemaversion=\"1.9\""));
        assert!(x.contains("objecttype=\"TrainStationMessage\""));
        assert!(x.contains("name=\"LocationCode\" value=\"Nkc,Nr\""));
        assert!(x.contains("value=\"Nkc,Nr\""));
        assert!(x.contains("ProductInformation.Description\" value=\"Mälartåg\""));
        assert!(x.contains("$dateadd(-12:00:00)"));
        assert!(x.contains("<INCLUDE>TimeAtLocation</INCLUDE>"));
    }

    #[test]
    fn empty_database_requests_four_days() {
        assert!(build_request("k", "Mälartåg", true).contains("$dateadd(-4.00:00:00)"));
    }

    #[test]
    fn operator_is_escaped() {
        assert!(build_request("k", "A&B", false).contains("value=\"A&amp;B\""));
    }
}
