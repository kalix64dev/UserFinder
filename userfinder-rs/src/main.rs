use reqwest::blocking::{Client, Response};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_LANGUAGE, USER_AGENT};
use serde::Deserialize;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::time::Duration;

const COLOR_BOLD_WHITE: &str = "\x1b[1;77m";
const COLOR_BOLD_GREEN: &str = "\x1b[1;92m";
const COLOR_BOLD_YELLOW: &str = "\x1b[1;93m";
const COLOR_RESET: &str = "\x1b[0m";

fn print_banner() {
    println!(
        "{bw} __   __  ______  _______  ______      _______  ___  __    _  ______   _______  ______ {r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|  | |  ||      ||       ||    _ |    |       ||   ||  |  | ||      | |       ||    _ |{r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|  | |  ||  ____||    ___||   | ||    |    ___||   ||   |_| ||  _    ||    ___||   | ||{r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|  |_|  || |____ |   |___ |   |_||_   |   |___ |   ||       || | |   ||   |___ |   |_||_ {r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|       ||____  ||    ___||    __  |  |    ___||   ||  _    || |_|   ||    ___||    __  |{r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|       | ____| ||   |___ |   |  | |  |   |    |   || | |   ||       ||   |___ |   |  | |{r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!(
        "{bw}|_______||______||_______||___|  |_|  |___|    |___||_|  |__||______| |_______||___|  |_|{r}",
        bw = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    println!("\n{y}             .:.:;..{w} UserFinder v1.0 Developer: misha korzhik {y}..;:.:.{r}", y = COLOR_BOLD_YELLOW, w = COLOR_BOLD_WHITE, r = COLOR_RESET);
    println!();
}

fn prompt_username() -> String {
    print!(
        "{g}[{w}>{r}{g}] Input Username:{r} ",
        g = COLOR_BOLD_GREEN,
        w = COLOR_BOLD_WHITE,
        r = COLOR_RESET
    );
    io::stdout().flush().ok();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read input");
    input.trim().to_string()
}

fn partial(username: &str) {
    let path = format!("{}.txt", username);
    if Path::new(&path).exists() {
        println!(
            "{g}[{w}+{r}{g}] Saved:{r}{w} {}{r}",
            path,
            g = COLOR_BOLD_GREEN,
            w = COLOR_BOLD_WHITE,
            r = COLOR_RESET
        );
    }
}

fn check_file(username: &str) {
    let path = format!("{}.txt", username);
    if Path::new(&path).exists() {
        print!(
            "{g}[{w}x{r}{g}] Removing previous file:{r}{w} {}",
            path,
            g = COLOR_BOLD_GREEN,
            w = COLOR_BOLD_WHITE,
            r = COLOR_RESET
        );
        println!("\n");
        let _ = fs::remove_file(&path);
    } else {
        println!();
    }
}

#[derive(Debug, Deserialize)]
struct GlobalIsResponse {
    #[serde(default)]
    stealers: Vec<StealerEntry>,
}

#[derive(Debug, Deserialize)]
struct StealerEntry {
    #[serde(default)]
    date_compromised: Option<String>,
    #[serde(default)]
    operating_system: Option<String>,
    #[serde(default)]
    computer_name: Option<String>,
    #[serde(default)]
    antiviruses: Option<serde_json::Value>,
    #[serde(default)]
    ip: Option<String>,
}

fn print_global_info_stealer(client: &Client, username: &str) {
    println!(
        "{g}[{w}>{r}{g}] Checking username{r}{w} {u}{r}{g} on global info-stealer: {r}",
        g = COLOR_BOLD_GREEN,
        w = COLOR_BOLD_WHITE,
        r = COLOR_RESET,
        u = username
    );

    let url = format!("https://cavalier.hudsonrock.com/api/json/v2/osint-tools/search-by-username?username={}", username);
    match client.get(&url).send() {
        Ok(resp) => {
            if let Ok(json) = resp.json::<GlobalIsResponse>() {
                if json.stealers.is_empty() {
                    println!(
                        "{w}[{r}{g}+{r}{w}] No result found\n",
                        w = COLOR_BOLD_WHITE,
                        g = COLOR_BOLD_GREEN,
                        r = COLOR_RESET
                    );
                } else {
                    for entry in json.stealers {
                        let antiviruses_str = match entry.antiviruses {
                            Some(v) => {
                                if v.is_array() {
                                    let list: Vec<String> = v
                                        .as_array()
                                        .unwrap_or(&vec![])
                                        .iter()
                                        .map(|x| x.as_str().unwrap_or("").to_string())
                                        .collect();
                                    list.join(", ")
                                } else if v.is_string() {
                                    v.as_str().unwrap_or("").to_string()
                                } else {
                                    String::new()
                                }
                            }
                            None => String::new(),
                        };

                        println!(
                            "{w}[{r}{g}+{r}{w}] date compromised : {}",
                            entry.date_compromised.unwrap_or_default(),
                            w = COLOR_BOLD_WHITE,
                            g = COLOR_BOLD_GREEN,
                            r = COLOR_RESET
                        );
                        println!(
                            "{w}[{r}{g}+{r}{w}] operating system : {}",
                            entry.operating_system.unwrap_or_default(),
                            w = COLOR_BOLD_WHITE,
                            g = COLOR_BOLD_GREEN,
                            r = COLOR_RESET
                        );
                        println!(
                            "{w}[{r}{g}+{r}{w}] anti viruses     : {}",
                            antiviruses_str,
                            w = COLOR_BOLD_WHITE,
                            g = COLOR_BOLD_GREEN,
                            r = COLOR_RESET
                        );
                        println!(
                            "{w}[{r}{g}+{r}{w}] computer name    : {}",
                            entry.computer_name.unwrap_or_default(),
                            w = COLOR_BOLD_WHITE,
                            g = COLOR_BOLD_GREEN,
                            r = COLOR_RESET
                        );
                        println!(
                            "{w}[{r}{g}+{r}{w}] ip address       : {}\n",
                            entry.ip.unwrap_or_default(),
                            w = COLOR_BOLD_WHITE,
                            g = COLOR_BOLD_GREEN,
                            r = COLOR_RESET
                        );
                    }
                }
            } else {
                println!(
                    "{w}[{r}{g}+{r}{w}] No result found\n",
                    w = COLOR_BOLD_WHITE,
                    g = COLOR_BOLD_GREEN,
                    r = COLOR_RESET
                );
            }
        }
        Err(_) => {
            println!(
                "{w}[{r}{g}+{r}{w}] No result found\n",
                w = COLOR_BOLD_WHITE,
                g = COLOR_BOLD_GREEN,
                r = COLOR_RESET
            );
        }
    }
}

#[derive(Clone)]
struct SiteCheck {
    name: &'static str,
    url_fmt: &'static str,
    // Any of these status codes => Not Found
    not_found_status: &'static [u16],
    // If any of these strings are contained in body => Not Found
    not_found_body_contains: &'static [&'static str],
    // If Location header contains any of these => Not Found
    not_found_location_contains: &'static [&'static str],
    // If any of these strings are in body => Found (overrides others)
    found_body_contains: &'static [&'static str],
}

fn build_client() -> Client {
    let mut headers = HeaderMap::new();
    headers.insert(
        ACCEPT_LANGUAGE,
        HeaderValue::from_static("en"),
    );
    headers.insert(
        USER_AGENT,
        HeaderValue::from_static(
            "Mozilla/5.0 (X11; U; Linux i686; en-US; rv:0.9.3) Gecko/20010801",
        ),
    );

    Client::builder()
        .default_headers(headers)
        .timeout(Duration::from_secs(20))
        .build()
        .expect("failed to build HTTP client")
}

fn fetch(client: &Client, url: &str) -> Result<Response, reqwest::Error> {
    client.get(url).send()
}

fn get_location_header(resp: &Response) -> String {
    resp.headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string()
}

fn check_and_report(client: &Client, username: &str, site: &SiteCheck) {
    print!(
        "{w}[{g}+{r}{w}] {name}: {r}",
        w = COLOR_BOLD_WHITE,
        g = COLOR_BOLD_GREEN,
        r = COLOR_RESET,
        name = site.name
    );
    io::stdout().flush().ok();

    let url = site.url_fmt.replace("{username}", username);

    let mut found = false;

    match fetch(client, &url) {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let loc_header = get_location_header(&resp);

            // Body loaded only if needed, consuming the response
            let body = if !site.not_found_body_contains.is_empty() || !site.found_body_contains.is_empty() {
                match resp.text() {
                    Ok(text) => text,
                    Err(_) => String::new(),
                }
            } else {
                String::new()
            };

            // Found overrides: if any pattern indicates found explicitly
            if !site.found_body_contains.is_empty()
                && site
                    .found_body_contains
                    .iter()
                    .any(|p| !p.is_empty() && body.contains(p))
            {
                found = true;
            } else {
                // Not found if status matches
                let mut not_found = !site.not_found_status.is_empty()
                    && site.not_found_status.contains(&status);

                // Also not found if body contains any pattern
                if !not_found && !site.not_found_body_contains.is_empty() {
                    not_found = site
                        .not_found_body_contains
                        .iter()
                        .any(|p| !p.is_empty() && body.contains(p));
                }

                // Also not found if Location header contains pattern
                if !not_found && !site.not_found_location_contains.is_empty() {
                    not_found = site
                        .not_found_location_contains
                        .iter()
                        .any(|p| !p.is_empty() && loc_header.contains(p));
                }

                found = !not_found;
            }
        }
        Err(_) => {
            found = false; // network error => consider not found
        }
    }

    if found {
        println!(
            "{g} Found!{r} {}",
            url,
            g = COLOR_BOLD_GREEN,
            r = COLOR_RESET
        );
        // Write to file
        let path = format!("{}.txt", username);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap_or_else(|_| panic!("failed to open {}", path));
        let _ = writeln!(file, "{}", url);
    } else {
        println!("{y}Not Found!{r}", y = COLOR_BOLD_YELLOW, r = COLOR_RESET);
    }
}

fn scanner(client: &Client, username: &str) {
    println!(
        "{g}[{w}>{r}{g}] Checking username{r}{w} {u}{r}{g} on social networks: {r}",
        g = COLOR_BOLD_GREEN,
        w = COLOR_BOLD_WHITE,
        r = COLOR_RESET,
        u = username
    );

    // Define sites (subset representative of the shell script, with status/pattern parity)
    let sites: Vec<SiteCheck> = vec![
        // Instagram
        SiteCheck {
            name: "Instagram",
            url_fmt: "https://www.instagram.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["The link you followed may be broken"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Facebook
        SiteCheck {
            name: "Facebook",
            url_fmt: "https://www.facebook.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["not found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Twitter
        SiteCheck {
            name: "Twitter",
            url_fmt: "https://www.twitter.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["page doesn’t exist", "page doesn't exist"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // YouTube
        SiteCheck {
            name: "YouTube",
            url_fmt: "https://www.youtube.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Blogger
        SiteCheck {
            name: "Blogger",
            url_fmt: "https://{username}.blogspot.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // GooglePlus (legacy)
        SiteCheck {
            name: "GooglePlus",
            url_fmt: "https://plus.google.com/+{username}/posts",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Reddit
        SiteCheck {
            name: "Reddit",
            url_fmt: "https://www.reddit.com/user/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // WordPress
        SiteCheck {
            name: "Wordpress",
            url_fmt: "https://{username}.wordpress.com",
            not_found_status: &[],
            not_found_body_contains: &["Do you want to register"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Pinterest
        SiteCheck {
            name: "Pinterest",
            url_fmt: "https://www.pinterest.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["?show_error"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Github
        SiteCheck {
            name: "Github",
            url_fmt: "https://www.github.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Tumblr
        SiteCheck {
            name: "Tumblr",
            url_fmt: "https://{username}.tumblr.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Flickr
        SiteCheck {
            name: "Flickr",
            url_fmt: "https://www.flickr.com/people/{username}",
            not_found_status: &[],
            not_found_body_contains: &["Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Steam
        SiteCheck {
            name: "Steam",
            url_fmt: "https://steamcommunity.com/id/{username}",
            not_found_status: &[],
            not_found_body_contains: &["The specified profile could not be found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Vimeo
        SiteCheck {
            name: "Vimeo",
            url_fmt: "https://vimeo.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // SoundCloud
        SiteCheck {
            name: "SoundCloud",
            url_fmt: "https://soundcloud.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Disqus
        SiteCheck {
            name: "Disqus",
            url_fmt: "https://disqus.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["404 NOT FOUND"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Medium
        SiteCheck {
            name: "Medium",
            url_fmt: "https://medium.com/@{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // DeviantART
        SiteCheck {
            name: "DeviantART",
            url_fmt: "https://{username}.deviantart.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // VK
        SiteCheck {
            name: "VK",
            url_fmt: "https://vk.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // About.me
        SiteCheck {
            name: "About.me",
            url_fmt: "https://about.me/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Spotify
        SiteCheck {
            name: "Spotify",
            url_fmt: "https://open.spotify.com/user/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // MixCloud
        SiteCheck {
            name: "MixCloud",
            url_fmt: "https://www.mixcloud.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["error-message"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Scribd
        SiteCheck {
            name: "Scribd",
            url_fmt: "https://www.scribd.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["show_404"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Badoo
        SiteCheck {
            name: "Badoo",
            url_fmt: "https://www.badoo.com/en/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Patreon
        SiteCheck {
            name: "Patreon",
            url_fmt: "https://www.patreon.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // BitBucket
        SiteCheck {
            name: "BitBucket",
            url_fmt: "https://bitbucket.org/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // CashMe
        SiteCheck {
            name: "CashMe",
            url_fmt: "https://cash.me/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Behance
        SiteCheck {
            name: "Behance",
            url_fmt: "https://www.behance.net/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // GoodReads
        SiteCheck {
            name: "GoodReads",
            url_fmt: "https://www.goodreads.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Instructables
        SiteCheck {
            name: "Instructables",
            url_fmt: "https://www.instructables.com/member/{username}",
            not_found_status: &[],
            not_found_body_contains: &["404 NOT FOUND"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Keybase
        SiteCheck {
            name: "Keybase",
            url_fmt: "https://keybase.io/{username}",
            not_found_status: &[],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Kongregate
        SiteCheck {
            name: "Kongregate",
            url_fmt: "https://kongregate.com/accounts/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // LiveJournal
        SiteCheck {
            name: "LiveJournal",
            url_fmt: "https://{username}.livejournal.com",
            not_found_status: &[],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // AngelList
        SiteCheck {
            name: "AngelList",
            url_fmt: "https://angel.co/{username}",
            not_found_status: &[],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Last.fm
        SiteCheck {
            name: "last.fm",
            url_fmt: "https://last.fm/user/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Dribbble
        SiteCheck {
            name: "Dribbble",
            url_fmt: "https://dribbble.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Codecademy
        SiteCheck {
            name: "Codecademy",
            url_fmt: "https://www.codecademy.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Gravatar
        SiteCheck {
            name: "Gravatar",
            url_fmt: "https://en.gravatar.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Pastebin (Location header)
        SiteCheck {
            name: "Pastebin",
            url_fmt: "https://pastebin.com/u/{username}",
            not_found_status: &[],
            not_found_body_contains: &[],
            not_found_location_contains: &["/index"],
            found_body_contains: &[],
        },
        // Foursquare
        SiteCheck {
            name: "Foursquare",
            url_fmt: "https://foursquare.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Roblox
        SiteCheck {
            name: "Roblox",
            url_fmt: "https://www.roblox.com/user.aspx?username={username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Gumroad
        SiteCheck {
            name: "Gumroad",
            url_fmt: "https://www.gumroad.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Newgrounds
        SiteCheck {
            name: "Newgrounds",
            url_fmt: "https://{username}.newgrounds.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Wattpad
        SiteCheck {
            name: "Wattpad",
            url_fmt: "https://www.wattpad.com/user/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Canva
        SiteCheck {
            name: "Canva",
            url_fmt: "https://www.canva.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // CreativeMarket
        SiteCheck {
            name: "CreativeMarket",
            url_fmt: "https://creativemarket.com/{username}",
            not_found_status: &[],
            not_found_body_contains: &["404eef72"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Trakt
        SiteCheck {
            name: "Trakt",
            url_fmt: "https://www.trakt.tv/users/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // 500px
        SiteCheck {
            name: "500px",
            url_fmt: "https://500px.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Buzzfeed
        SiteCheck {
            name: "Buzzfeed",
            url_fmt: "https://buzzfeed.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // TripAdvisor
        SiteCheck {
            name: "TripAdvisor",
            url_fmt: "https://tripadvisor.com/members/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // HubPages
        SiteCheck {
            name: "HubPages",
            url_fmt: "https://{username}.hubpages.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Contently
        SiteCheck {
            name: "Contently",
            url_fmt: "https://{username}.contently.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Houzz
        SiteCheck {
            name: "Houzz",
            url_fmt: "https://houzz.com/user/{username}",
            not_found_status: &[],
            not_found_body_contains: &["an error has occurred"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // blip.fm
        SiteCheck {
            name: "blip.fm",
            url_fmt: "https://blip.fm/{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Wikipedia
        SiteCheck {
            name: "Wikipedia",
            url_fmt: "https://www.wikipedia.org/wiki/User:{username}",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // HackerNews
        SiteCheck {
            name: "HackerNews",
            url_fmt: "https://news.ycombinator.com/user?id={username}",
            not_found_status: &[],
            not_found_body_contains: &["No such user"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // CodeMentor
        SiteCheck {
            name: "CodeMentor",
            url_fmt: "https://www.codementor.io/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // ReverbNation
        SiteCheck {
            name: "ReverbNation",
            url_fmt: "https://www.reverbnation.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Designspiration
        SiteCheck {
            name: "Designspiration",
            url_fmt: "https://www.designspiration.net/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Bandcamp
        SiteCheck {
            name: "Bandcamp",
            url_fmt: "https://www.bandcamp.com/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // ColourLovers
        SiteCheck {
            name: "ColourLovers",
            url_fmt: "https://www.colourlovers.com/love/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // IFTTT
        SiteCheck {
            name: "IFTTT",
            url_fmt: "https://www.ifttt.com/p/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Ebay
        SiteCheck {
            name: "Ebay",
            url_fmt: "https://www.ebay.com/usr/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["eBay Profile - error"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Slack
        SiteCheck {
            name: "Slack",
            url_fmt: "https://{username}.slack.com",
            not_found_status: &[404],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // OkCupid
        SiteCheck {
            name: "OkCupid",
            url_fmt: "https://www.okcupid.com/profile/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Trip (Skyscanner)
        SiteCheck {
            name: "Trip",
            url_fmt: "https://www.trip.skyscanner.com/user/{username}",
            not_found_status: &[404, 410],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Ello
        SiteCheck {
            name: "Ello",
            url_fmt: "https://ello.co/{username}",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
        // Tracky (Found if body contains 'profile:username')
        SiteCheck {
            name: "Tracky",
            url_fmt: "https://tracky.com/user/{username}",
            not_found_status: &[],
            not_found_body_contains: &[],
            not_found_location_contains: &[],
            found_body_contains: &["profile:username"],
        },
        // Tripit (Not Found if Location header goes to home)
        SiteCheck {
            name: "Tripit",
            url_fmt: "https://www.tripit.com/people/{username}#/profile/basic-info",
            not_found_status: &[],
            not_found_body_contains: &[],
            not_found_location_contains: &["https://www.tripit.com/home", "/home"],
            found_body_contains: &[],
        },
        // Basecamp
        SiteCheck {
            name: "Basecamp",
            url_fmt: "https://{username}.basecamphq.com/login",
            not_found_status: &[404],
            not_found_body_contains: &["404 Not Found"],
            not_found_location_contains: &[],
            found_body_contains: &[],
        },
    ];

    for site in &sites {
        check_and_report(client, username, site);
    }

    partial(username);
}

fn main() {
    print_banner();

    let username = prompt_username();

    // Setup Ctrl-C handler after username is known
    {
        let username_for_signal = username.clone();
        let _ = ctrlc::set_handler(move || {
            eprintln!("");
            partial(&username_for_signal);
            process::exit(1);
        });
    }

    check_file(&username);

    let client = build_client();

    print_global_info_stealer(&client, &username);
    scanner(&client, &username);
}
