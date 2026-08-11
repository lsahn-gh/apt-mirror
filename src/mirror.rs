use std::time::{Duration, Instant};
use reqwest::Client;

#[derive(Debug, Clone)]
pub struct Mirror {
    pub name: &'static str,
    pub url: &'static str,
    pub country: &'static str,
}

#[derive(Debug)]
pub struct MirrorResult {
    pub mirror: Mirror,
    pub latency: Option<Duration>,
    pub status: Result<u16, String>,
}

// list up mirror servers
pub fn get_default_mirrors() -> Vec<Mirror> {
    vec![
        Mirror { name: "Ubuntu Ports (Official)", url: "http://ports.ubuntu.com/ubuntu-ports/", country:
  "Global" },
        Mirror { name: "Kakao Mirror", url: "http://mirror.kakao.com/ubuntu-ports/", country: "KR" },
        Mirror { name: "Harukasan Mirror", url: "http://ftp.harukasan.org/ubuntu-ports/", country: "KR" },
        Mirror { name: "LANL Mirror", url: "http://mirror.lanl.gov/ubuntu-ports/", country: "US" },
        Mirror { name: "JAIST Mirror", url: "http://ftp.jaist.ac.jp/pub/Linux/ubuntu-ports/", country: "JP"
  },
        Mirror { name: "RIKEN Mirror", url: "http://ftp.riken.jp/Linux/ubuntu-ports/", country: "JP" },
        Mirror { name: "NCTU Mirror", url: "http://free.nctu.edu.tw/ubuntu-ports/", country: "TW" },
        Mirror { name: "Anuna Mirror", url: "http://mirror.anuna.net/ubuntu-ports/", country: "SG" },
    ]
}

// when 'async' keyword used:
// - return 'Future' instead of call the function.
pub async fn test_mirror_latency(client: &Client, mirror: Mirror) -> MirrorResult {
    let start = Instant::now();
    // send HTTP HEAD request, so make the payload smaller than request body.
    let res = client.head(mirror.url).send().await;
    let elapsed = start.elapsed();

    match res {
        Ok(response) => MirrorResult {
            mirror,
            latency: Some(elapsed),
            status: Ok(response.status().as_u16()),
        },
        Err(err) => MirrorResult {
            mirror,
            latency: None,
            status: Err(err.to_string()),
        },
    }
}
