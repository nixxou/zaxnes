//! The Super Mario Club port against the original: a whole session (login, PIN, every menu,
//! every list, the searches, the questionnaires) replayed through SMC-Server (Python, MIT) and
//! recorded in `data/smc_session.json`; this port must answer every request byte for byte.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zax_fns_server::smc::Smc;

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn the_port_answers_as_smc_server_does() {
    let log: serde_json::Value =
        serde_json::from_str(include_str!("data/smc_session.json")).unwrap();
    let smc = Smc::new().unwrap();
    let mut session = smc.session();
    let mut checked = 0;
    for (n, exchange) in log.as_array().unwrap().iter().enumerate() {
        let request = unhex(exchange["request"].as_str().unwrap());
        let want: Vec<Vec<u8>> = exchange["replies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| unhex(r.as_str().unwrap()))
            .collect();
        let got = session.replies_to(&request);
        assert_eq!(
            want,
            got,
            "exchange {n}, request {:?}",
            String::from_utf8_lossy(&request)
        );
        checked += want.len();
    }
    assert!(checked > 100, "{checked} replies checked");
}
