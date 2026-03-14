use serde::Deserialize;

#[derive(Deserialize)]
struct Story{
    title: String,
    url: Option<String>,
    score: u32,
    by: String,
    descendants: u16,
}

fn main() {
    println!("Top 10 Hack News News that will rock the shock out of you!\n");

    let client = reqwest::blocking::Client::new();

    let top_ids: Vec<u64> = client
        .get("https://hacker-news.firebaseio.com/v0/topstories.json")
        .send()
        .expect("Failed to Send to the API")
        .json()
        .expect("Failed to parse JSON");

    for (i, id) in top_ids.iter().take(10).enumerate(){
        let url = format!("https://hacker-news.firebaseio.com/v0/item/{id}.json");

        let story: Story = client
            .get(&url)
            .send()
            .expect("Failed to Send to the API")
            .json()
            .expect("Failed to parse JSON");

        let link = story.url.as_deref().unwrap_or("(no URL)");
        println!("{}. {} by {} with {} points", i + 1, story.title, story.by, story.score);
        println!("URL: {}", link);
        println!("Total Comments: {}", story.descendants);
        println!("");
    }

}
