use crate::body::Body;
use crate::{
	config::{Config, CONFIG},
	server::RequestExt,
	utils::{ErrorTemplate, Preferences},
};
use askama::Template;
use build_html::{Container, Html, HtmlContainer, Table};
use hyper::{http::Error, Request, Response};
use serde::{ser::SerializeMap, Deserialize, Serialize, Serializer};
use std::sync::LazyLock;
use time::{macros::format_description, OffsetDateTime};

const SCORE_EXPLANATION: &str = "<details><summary>How the score is calculated</summary>\
<p>The score is how much Redlib currently prefers a backend: its recent success, blended with its configured position and halved for backends that use a Reddit session.</p>\
<pre><code>score = (S + 4·P) / (N + 4) / w</code></pre>\
<ul>\
<li><code>S</code>, <code>N</code>: successes and attempts. A page counts 1, a block 0, a network error ½. Results fade with a half-life of 10 minutes.</li>\
<li><code>P</code>: start value from the configured position, <code>0.5 · (n − i) / n · w</code> for place <code>i</code> (from 0) of <code>n</code>.</li>\
<li><code>w</code>: weight, 2 for session backends, otherwise 1.</li>\
</ul>\
<p>Highest score is tried first. A backend has to score 10% higher to overtake the one before it. A backend that's never tried keeps its start score.</p>\
</details>";

/// This is the local static that is initialized at runtime (technically at
/// the first request to the info endpoint) and contains the data
/// retrieved from the info endpoint.
pub static INSTANCE_INFO: LazyLock<InstanceInfo> = LazyLock::new(InstanceInfo::new);

/// Handles instance info endpoint
pub async fn instance_info(req: Request<Body>) -> Result<Response<Body>, String> {
	// This will retrieve the extension given, or create a new string - which will
	// simply become the last option, an HTML page.
	let extension = req.param("extension").unwrap_or_default();
	let response = match extension.as_str() {
		"json" => info_json(),
		"html" | "" => info_html(&req),
		_ => {
			let error = ErrorTemplate {
				msg: "Error: Invalid info extension".into(),
				detail: String::new(),
				reddit_url: String::new(),
				blocked: false,
				subreddits: Vec::new(),
				prefs: Preferences::new(&req),
				url: req.uri().to_string(),
			}
			.render()
			.unwrap();
			Response::builder().status(404).header("content-type", "text/html; charset=utf-8").body(error.into())
		}
	};
	response.map_err(|err| format!("{err}"))
}

fn info_json() -> Result<Response<Body>, Error> {
	if let Ok(body) = serde_json::to_string(&*INSTANCE_INFO) {
		Response::builder().status(200).header("content-type", "application/json").body(body.into())
	} else {
		Response::builder()
			.status(500)
			.header("content-type", "text/plain")
			.body(Body::from("Error serializing JSON"))
	}
}

fn info_html(req: &Request<Body>) -> Result<Response<Body>, Error> {
	let message = MessageTemplate {
		title: String::from("Instance information"),
		body: INSTANCE_INFO.to_table(),
		prefs: Preferences::new(req),
		url: req.uri().to_string(),
	}
	.render()
	.unwrap();
	Response::builder().status(200).header("content-type", "text/html; charset=utf8").body(Body::from(message))
}
#[derive(Serialize, Deserialize, Default)]
pub struct InstanceInfo {
	package_name: String,
	crate_version: String,
	pub git_commit: String,
	deploy_date: String,
	compile_mode: String,
	deploy_unix_ts: i64,
	#[serde(serialize_with = "serialize_public_config")]
	config: Config,
}

/// The settings `/info.json` publishes, by their config keys.
///
/// This is an allowlist on purpose. `/info.json` is public, and `Config` also
/// holds credentials, so a setting is only published once it is named here.
/// A setting added later (a new credential, or a carried branch's OIDC or MCP
/// settings) stays out of `/info.json` until someone adds it to this list, and
/// `skip_serializing` on the field is a second line of defense, not the only
/// one. Settings that say nothing useful to visitors (listener address and
/// port, HSTS, IPv4/IPv6-only) are left off as well.
///
/// The HTML `/info` page lists the settings it shows by hand in `to_table`, so
/// it is an allowlist already.
const PUBLIC_CONFIG_KEYS: &[&str] = &[
	"REDLIB_SFW_ONLY",
	"REDLIB_DEFAULT_THEME",
	"REDLIB_DEFAULT_FRONT_PAGE",
	"REDLIB_DEFAULT_LAYOUT",
	"REDLIB_DEFAULT_WIDE",
	"REDLIB_DEFAULT_COMMENT_SORT",
	"REDLIB_DEFAULT_POST_SORT",
	"REDLIB_DEFAULT_BLUR_SPOILER",
	"REDLIB_DEFAULT_SHOW_NSFW",
	"REDLIB_DEFAULT_BLUR_NSFW",
	"REDLIB_DEFAULT_USE_HLS",
	"REDLIB_DEFAULT_HIDE_HLS_NOTIFICATION",
	"REDLIB_DEFAULT_HIDE_AWARDS",
	"REDLIB_DEFAULT_HIDE_SIDEBAR_AND_SUMMARY",
	"REDLIB_DEFAULT_HIDE_SCORE",
	"REDLIB_DEFAULT_SUBSCRIPTIONS",
	"REDLIB_DEFAULT_FILTERS",
	"REDLIB_DEFAULT_DISABLE_VISIT_REDDIT_CONFIRMATION",
	"REDLIB_BANNER",
	"REDLIB_ROBOTS_DISABLE_INDEXING",
	"REDLIB_PUSHSHIFT_FRONTEND",
	"REDLIB_ENABLE_RSS",
	"REDLIB_ENABLE_REDGIFS",
	"REDLIB_ENABLE_GIPHY",
	"REDLIB_ENABLE_SCRAPE_FALLBACK",
	"REDLIB_ENABLE_GQL",
	"REDLIB_SCRAPE_COMMENT_PREFETCH",
	"REDLIB_FULL_URL",
	"REDLIB_DEFAULT_REMOVE_DEFAULT_FEEDS",
	"REDLIB_SOURCE_URL",
	"REDLIB_DEFAULT_GEO_FILTER",
	"REDLIB_DEFAULT_CLEAN_URLS",
	"REDLIB_DEFAULT_POSTS_PER_PAGE",
	"REDLIB_DEFAULT_MAX_COMMENT_THREAD_DEPTH",
	"REDLIB_DEFAULT_MORE_REPLIES_NEW_PAGE",
	"REDLIB_DEFAULT_LIGHT_THEME",
	"REDLIB_DEFAULT_DARK_THEME",
	"REDLIB_DEFAULT_SHARE_LINK",
	"REDLIB_STALE_CACHE_MB",
	"REDLIB_STALE_CACHE_MAX_AGE",
	"REDLIB_ENDPOINTS",
	"REDLIB_ENDPOINTS_POST",
	"REDLIB_ENDPOINTS_COMMENTS",
	"REDLIB_ENDPOINTS_LISTING",
	"REDLIB_ENDPOINTS_ALL",
	"REDLIB_ENDPOINTS_SUBREDDIT",
	"REDLIB_ENDPOINTS_USER",
	"REDLIB_ENDPOINTS_SEARCH",
	"REDLIB_ENDPOINTS_WIKI",
	"REDLIB_ENDPOINTS_DUPLICATES",
];

/// The `config` entries of `/info.json`: the settings named in
/// `PUBLIC_CONFIG_KEYS` and nothing else, in that order.
fn public_config_entries<T: Serialize>(config: &T) -> Vec<(&'static str, serde_json::Value)> {
	let all = serde_json::to_value(config).unwrap_or_default();
	PUBLIC_CONFIG_KEYS.iter().filter_map(|key| all.get(key).map(|value| (*key, value.clone()))).collect()
}

fn serialize_public_config<S: Serializer>(config: &Config, serializer: S) -> Result<S::Ok, S::Error> {
	let entries = public_config_entries(config);
	let mut map = serializer.serialize_map(Some(entries.len()))?;
	for (key, value) in &entries {
		map.serialize_entry(key, value)?;
	}
	map.end()
}

impl InstanceInfo {
	pub fn new() -> Self {
		Self {
			package_name: env!("CARGO_PKG_NAME").to_string(),
			crate_version: env!("REDLIB_VERSION").to_string(),
			git_commit: env!("GIT_HASH").to_string(),
			deploy_date: OffsetDateTime::now_local()
				.unwrap_or_else(|_| OffsetDateTime::now_utc())
				.format(format_description!(
					"[year]-[month]-[day] [hour]:[minute]:[second] [offset_hour sign:mandatory]:[offset_minute]"
				))
				.unwrap_or_default(),
			#[cfg(debug_assertions)]
			compile_mode: "Debug".into(),
			#[cfg(not(debug_assertions))]
			compile_mode: "Release".into(),
			deploy_unix_ts: OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc()).unix_timestamp(),
			config: CONFIG.clone(),
		}
	}
	fn to_table(&self) -> String {
		let mut container = Container::default().with_attributes([("id", "instance_info")]);
		if let Some(banner) = &self.config.banner {
			container.add_header(3, "Instance banner");
			container.add_raw("<br />");
			container.add_paragraph(banner);
			container.add_raw("<br />");
		}
		let source = crate::utils::get_source_url();
		let commit = format!(
			"<a href=\"{source}/commit/{full}\" title=\"{full}\">{short}</a>",
			full = self.git_commit.trim(),
			short = crate::utils::short_git_hash()
		);
		let source_link = format!("<a href=\"{source}\">{source}</a>");
		let version = format!("<a href=\"{}\">{}</a>", crate::utils::version_url(), crate::utils::version());
		container.add_table(
			Table::from([
				["Package name", &self.package_name],
				["Version", &version],
				["Source", &source_link],
				["Git commit", &commit],
				["Deploy date", &self.deploy_date],
				["Deploy timestamp", &self.deploy_unix_ts.to_string()],
				["Compile mode", &self.compile_mode],
				["SFW only", &effective(&self.config.sfw_only, "off")],
				["Pushshift frontend", &effective(&self.config.pushshift, crate::config::DEFAULT_PUSHSHIFT_FRONTEND)],
				["RSS enabled", &effective(&self.config.enable_rss, "off")],
				["RedGifs enabled", &effective(&self.config.enable_redgifs, "on")],
				["GIPHY enabled", &effective(&self.config.enable_giphy, "on")],
				["Scrape fallback enabled", &effective(&self.config.enable_scrape_fallback, "on")],
				["GraphQL fallback enabled", &effective(&self.config.enable_gql, "on")],
				["Scrape comment prefetch", &effective(&self.config.scrape_comment_prefetch, "0")],
				["Full URL", &effective(&self.config.full_url, "none")],
				["Remove default feeds", &effective(&self.config.default_remove_default_feeds, "off")],
				["OIDC login", &effective(&self.config.oidc_enabled, "off")],
			])
			.with_header_row(["Settings"]),
		);
		container.add_raw("<br />");
		container
			.add_table(Table::from(crate::backends::status().into_iter().map(|(kind, scores)| [kind.to_string(), scores])).with_header_row(["Backends, current order and score"]));
		container.add_raw(SCORE_EXPLANATION);
		container.add_raw("<br />");
		container.add_table(
			Table::from([
				["Hide awards", &effective(&self.config.default_hide_awards, "off")],
				["Hide score", &effective(&self.config.default_hide_score, "off")],
				["Theme", &effective(&self.config.default_theme, "system")],
				["Light theme", &effective(&self.config.default_light_theme, "default")],
				["Dark theme", &effective(&self.config.default_dark_theme, "default")],
				["Front page", &effective(&self.config.default_front_page, "default")],
				["Layout", &effective(&self.config.default_layout, "card")],
				["Wide", &effective(&self.config.default_wide, "off")],
				["Comment sort", &effective(&self.config.default_comment_sort, "confidence")],
				["Post sort", &effective(&self.config.default_post_sort, "hot")],
				["Blur Spoiler", &effective(&self.config.default_blur_spoiler, "off")],
				["Show NSFW", &effective(&self.config.default_show_nsfw, "off")],
				["Blur NSFW", &effective(&self.config.default_blur_nsfw, "off")],
				["Use HLS", &effective(&self.config.default_use_hls, "off")],
				["Hide HLS notification", &effective(&self.config.default_hide_hls_notification, "off")],
				["Subscriptions", &effective(&self.config.default_subscriptions, "none")],
				["Filters", &effective(&self.config.default_filters, "none")],
				["r/Popular region", &effective(&self.config.default_geo_filter, "GLOBAL")],
				["Clean URLs", &effective(&self.config.default_clean_urls, "off")],
				["Posts per page", &effective(&self.config.default_posts_per_page, "25")],
				["Max comment thread depth", &effective(&self.config.default_max_comment_thread_depth, "0")],
				["Always open replies in thread view", &effective(&self.config.default_more_replies_new_page, "off")],
				[
					"Share link",
					&effective(&self.config.default_share_link, &crate::utils::share_base("", None, self.config.full_url.as_deref())),
				],
			])
			.with_header_row(["Default preferences"]),
		);
		container.to_html_string().replace("<th>", "<th colspan=\"2\">")
	}
}
/// The configured value, or the value Redlib uses when it is unset or empty.
fn effective(value: &Option<String>, default: &str) -> String {
	match value.as_deref() {
		Some(value) if !value.is_empty() => value.to_string(),
		_ => format!("{default} (default)"),
	}
}

#[derive(Template)]
#[template(path = "message.html")]
pub(crate) struct MessageTemplate {
	pub(crate) title: String,
	pub(crate) body: String,
	pub(crate) prefs: Preferences,
	pub(crate) url: String,
}

#[cfg(test)]
mod allowlist_tests {
	use super::{public_config_entries, InstanceInfo, PUBLIC_CONFIG_KEYS};
	use crate::config::Config;
	use serde::Serialize;
	use std::collections::BTreeSet;

	/// A config that has grown a setting `/info.json` doesn't know about,
	/// the way a future setting or a carried branch's would.
	#[derive(Serialize)]
	struct ConfigWithNewSecret {
		#[serde(flatten)]
		config: Config,
		#[serde(rename = "REDLIB_NEW_SECRET")]
		new_secret: String,
		#[serde(rename = "REDLIB_OIDC_CLIENT_SECRET")]
		oidc_client_secret: String,
	}

	fn json_config_keys(info: &InstanceInfo) -> BTreeSet<String> {
		let json = serde_json::to_value(info).unwrap();
		json["config"].as_object().unwrap().keys().cloned().collect()
	}

	#[test]
	fn a_setting_that_is_not_on_the_allowlist_never_appears() {
		let config = ConfigWithNewSecret {
			config: Config::default(),
			new_secret: "canary-new-secret".into(),
			oidc_client_secret: "canary-oidc-secret".into(),
		};
		let entries = public_config_entries(&config);
		let json = serde_json::to_string(&entries).unwrap();
		assert!(!json.contains("canary"), "a field nobody put on the allowlist leaked: {json}");
		assert!(entries.iter().all(|(key, _)| PUBLIC_CONFIG_KEYS.contains(key)));
	}

	#[test]
	fn info_json_config_has_exactly_the_allowlisted_keys() {
		let info = InstanceInfo::default();
		let expected: BTreeSet<String> = PUBLIC_CONFIG_KEYS.iter().map(|key| key.to_string()).collect();
		assert_eq!(json_config_keys(&info), expected);
	}

	#[test]
	fn every_allowlisted_key_is_a_real_setting() {
		// A typo in the allowlist would silently hide a setting. Give every
		// allowlisted key a value and expect each to come back.
		let values: serde_json::Map<String, serde_json::Value> = PUBLIC_CONFIG_KEYS.iter().map(|key| (key.to_string(), "set".into())).collect();
		let config: Config = serde_json::from_value(values.into()).unwrap();
		let entries = public_config_entries(&config);
		assert!(entries.iter().all(|(_, value)| value == "set"), "{entries:?}");
		assert_eq!(entries.len(), PUBLIC_CONFIG_KEYS.len());
	}

	#[test]
	fn credentials_and_listener_settings_are_not_published() {
		let secret_keys = [
			"REDLIB_REDDIT_COOKIE",
			"REDLIB_REDDIT_COOKIE_FILE",
			"REDLIB_LISTEN_PORT",
			"REDLIB_LISTEN_ADDRESS",
			"REDLIB_HSTS",
			"REDLIB_IPV4_ONLY",
			"REDLIB_IPV6_ONLY",
		];
		for key in secret_keys {
			assert!(!PUBLIC_CONFIG_KEYS.contains(&key), "{key} must not be on the /info.json allowlist");
		}
	}
}

#[cfg(test)]
mod tests {
	use super::effective;

	#[test]
	fn effective_shows_the_default_when_unset() {
		assert_eq!(effective(&Some("on".into()), "off"), "on");
		assert_eq!(effective(&None, "on"), "on (default)");
		assert_eq!(effective(&Some(String::new()), "none"), "none (default)");
	}
}
