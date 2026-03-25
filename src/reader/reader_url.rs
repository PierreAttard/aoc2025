use reqwest::{Client};
use reqwest::header::{COOKIE};

pub async fn load_url(url: &str) -> Result<String, reqwest::Error> {
    let client = Client::new();
    let cook: &str = "session=53616c7465645f5f23b74e59d3bb5dab56561276471a96a2692efc58f4b9e2d3abc8300822dfa0c3de5a9d43b6698195e06332080596e14737261ca3ec62741d";
    // let header = HeaderValue::from_str(cook).unwrap();
    // let client = client_builder.cookie_provider(header).cookie_store(true).build().unwrap();
    // let client: Client = Client::new();
    let res: String = client
        .get(url)
        .header(COOKIE, cook)
        .send()
        .await?
        .text()
        .await?;
    Ok(res)
}