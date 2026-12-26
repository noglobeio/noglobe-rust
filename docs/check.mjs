// Checks the README and the wiki: links, anchors, and every example against a server.
//   node clients/rust/docs/check.mjs                                        links only
//   node clients/test-server.mjs -- node clients/rust/docs/check.mjs        everything
// --web also asks for the addresses outside of the pages. Needs openssl, curl and cargo.
//
// How an example is run: a program as it is; a function with `storage: &Client` or `admin: &Admin`
// gets a main that calls it; tests with `cargo test`. Only the invented addresses are replaced.
// Before each, the server is emptied and has a bucket "statements". The keys have the policies
// that the pages name, so that a missing permission shows.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";

const docs = new URL(".", import.meta.url).pathname;
const library = join(docs, "..");
const wiki = readdirSync(join(docs, "wiki")).filter((f) => f.endsWith(".md"));
const pages = new Map(wiki.map((f) => [f, readFileSync(join(docs, "wiki", f), "utf8")]));
pages.set("README.md", readFileSync(join(library, "README.md"), "utf8"));
let bad = 0;
const fail = (text) => { console.error(`FAILED ${text}`); bad++; };

// ---- links
const prose = (text) => text.replace(/^ *```[\s\S]*?^ *```/gm, "");
const anchors = (text) => [...prose(text).matchAll(/^#+ (.+)$/gm)].map(([, t]) =>
  t.replace(/`/g, "").toLowerCase().replace(/[^\p{L}\p{N}\-_ ]/gu, "").replace(/ /g, "-"));
const OWN = "https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/";
const outside = new Set();
for (const [page, text] of pages)
  for (const [, to] of prose(text).matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^https?:/.test(to) && !to.startsWith(OWN)) { outside.add(to); continue; }
    if (page === "README.md" && !to.startsWith(OWN)) fail(`${page}: ${to} is not absolute`);
    const [file, anchor] = to.replace(OWN, "").split("#");
    const target = pages.get(file || page);
    if (!target) fail(`${page}: ${to} does not exist`);
    else if (anchor && !anchors(target).includes(anchor)) fail(`${page}: ${to} has no such heading`);
  }
if (process.argv.includes("--web"))
  for (const to of outside) {
    const r = await fetch(to, { headers: { "user-agent": "curl/8" } }).catch((e) => ({ status: e.message }));
    const anchor = new URL(to).hash.slice(1);
    const there = r.status === 200 && (!anchor || (await r.text()).includes(`id="${anchor}"`));
    console.log(`${there ? "ok" : "??"} ${r.status} ${to}`);
  }
console.log(`links: ${bad ? "see above" : "ok"}`);

// ---- examples
const endpoint = process.env.NOGLOBE_ENDPOINT;
if (!endpoint) process.exit(bad ? 1 : 0);
const work = mkdtempSync(join(tmpdir(), "noglobe-docs-"));
const LOCAL = /"(https:\/\/(files|console)\.example\.com|http:\/\/storage\.internal:9000)"/g;
const free = await new Promise((done) => {
  const s = createServer().listen(0, "127.0.0.1", () => { const { port } = s.address(); s.close(() => done(port)); });
});
const examples = [];
for (const [page, text] of pages) {
  const blocks = [...text.matchAll(/^```(\S*)\n([\s\S]*?)^```/gm)].map(([, kind, code]) => ({ kind, code }));
  blocks.forEach(({ kind, code }, i) => {
    if (!/^rust(,no_run)?$/.test(kind)) return;
    const name = `${page.replace(/\W/g, "_").toLowerCase()}_${examples.length}`;
    // What belongs to a program that serves: the commands and the script after it.
    const next = blocks.slice(i + 1, i + 4);
    const until = next.findIndex((b) => b.kind.startsWith("rust"));
    const after = (until < 0 ? next : next.slice(0, until)).filter((b) => /^(sh|js)$/.test(b.kind));
    let source = code.replace(LOCAL, "&std::env::var(\"NOGLOBE_ENDPOINT\").unwrap()").replace("127.0.0.1:3000", `127.0.0.1:${free}`);
    const kindOf = /#\[(tokio::)?test\]/.test(code) ? "test" : /axum::serve/.test(code) ? "server" : "program";
    if (kindOf !== "test" && !/fn main\(/.test(code)) {
      const [, asynchronous, f, type] = /^(async )?fn (\w+)\(\w+: &(Client|Admin)\)/m.exec(code) ?? [];
      if (!f) return fail(`${page}: an example that cannot be run:\n${code}`);
      source += `
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let variable = |name| std::env::var(name).unwrap();
    let it = noglobe::${type}::new(&variable("NOGLOBE_ENDPOINT"), variable("NOGLOBE_ACCESS_KEY"), variable("NOGLOBE_SECRET_KEY"))?;
    Ok(${f}(&it)${asynchronous ? ".await" : ""}?)
}
`;
    }
    mkdirSync(join(work, kindOf === "test" ? "tests" : "src/bin"), { recursive: true });
    writeFileSync(join(work, kindOf === "test" ? "tests" : "src/bin", `${name}.rs`), source);
    examples.push({ page, name, kindOf, after, admin: /Admin/.test(code) });
  });
}

// Empties the server and gives out keys with the policies of the pages.
const policies = (page) => [...pages.get(page).matchAll(/^ *```json\n([\s\S]*?)^ *```/gm)].map(([, t]) => JSON.stringify(JSON.parse(t)));
writeFileSync(join(work, "src/bin/reset.rs"), `
use noglobe::*;
#[tokio::main]
async fn main() -> Result<(), Error> {
    let v = |n| std::env::var(n).unwrap();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let admin = Admin::new(&v("NOGLOBE_ENDPOINT"), v("NOGLOBE_ACCESS_KEY"), v("NOGLOBE_SECRET_KEY"))?;
    let client = Client::new(&v("NOGLOBE_ENDPOINT"), v("NOGLOBE_ACCESS_KEY"), v("NOGLOBE_SECRET_KEY"))?;
    for user in admin.list_users().await?.users.iter().filter(|u| !u.is_root) {
        admin.delete_user(&user.name).await?;
    }
    for bucket in admin.list_buckets().await?.buckets {
        let mut files = client.list(&bucket.name, "");
        while let Some(file) = files.next().await? {
            client.delete(&bucket.name, &file.key).await?;
        }
        admin.delete_bucket(&bucket.name).await?;
    }
    admin.create_bucket(&CreateBucketRequest { name: "statements".into(), ..Default::default() }).await?;
    let user = CreateUserRequest { name: "docs".into(), policies: Some(vec!["ConsoleAdmin".into()]), ..Default::default() };
    admin.create_user(&user).await?;
    let request = CreateAccessKeyRequest { policy: Some(args[0].clone()), ..Default::default() };
    let key = admin.create_access_key("docs", &request).await?;
    // For the examples that delete a folder and switch a key off.
    for key in ["2025/11/a.txt", "2025/12/b.txt"] {
        client.upload("statements", key, "old", UploadOptions::default()).await?;
    }
    let mailer = CreateAccessKeyRequest { description: Some("statement mailer".into()), ..Default::default() };
    admin.create_user(&CreateUserRequest { name: "mailer".into(), ..Default::default() }).await?;
    admin.create_access_key("mailer", &mailer).await?;
    println!("{} {}", key.access_key_id, key.secret_key);
    Ok(())
}`);
writeFileSync(join(work, "Cargo.toml"), `[package]
name = "examples"
version = "0.0.0"
edition = "2024"
[dependencies]
noglobe-client = { path = ${JSON.stringify(library)} }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
axum = "0.8"
serde_json = "1"
[lints.rust]
warnings = "deny"
[workspace]
`);
writeFileSync(join(work, "src/lib.rs"), "");
const cargo = (...args) => spawnSync("cargo", args, { cwd: work, stdio: "inherit" }).status === 0;
if (!cargo("build", "-q", "-j", "3", "--all-targets")) { fail("the examples do not compile"); process.exit(1); }
const bin = (name) => join(process.env.CARGO_TARGET_DIR ?? join(work, "target"), "debug", name);

const place = mkdtempSync(join(tmpdir(), "noglobe-docs-run-"));
mkdirSync(join(place, "outbox"));
for (const f of ["statement.pdf", "outbox/1842.pdf", "outbox/1843.pdf"]) writeFileSync(join(place, f), `%PDF-1.7 ${f}\n`);
spawnSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", join(place, "ca.key"), "-out", join(place, "ca.pem"), "-subj", "/CN=example", "-days", "2"]);

for (const e of examples) {
  const policy = e.admin ? policies("Administration.md")[0] : ["Send-a-file-to-a-customer.md", "Home.md", "Getting-started.md"].includes(e.page) ? policies("Send-a-file-to-a-customer.md")[0] : policies("README.md")[0];
  const reset = spawnSync(bin("reset"), [policy], { encoding: "utf8" });
  if (reset.status !== 0) { fail(`reset: ${reset.stderr}`); break; }
  const [access, secret] = reset.stdout.trim().split(" ");
  const env = { ...process.env, NOGLOBE_ACCESS_KEY: access, NOGLOBE_SECRET_KEY: secret };
  console.log(`\n---- ${e.page}: ${e.name}`);
  if (e.kindOf === "test") {
    if (spawnSync("cargo", ["test", "-q", "--test", e.name], { cwd: work, stdio: "inherit", env }).status !== 0) fail(e.name);
    continue;
  }
  if (e.kindOf === "server") {
    const server = spawn(bin(e.name), { cwd: place, stdio: "inherit", env });
    const base = `http://127.0.0.1:${free}`;
    for (let i = 0; i < 100; i++) { if (await fetch(base).then(() => true, () => false)) break; await new Promise((r) => setTimeout(r, 50)); }
    for (const { kind, code } of e.after) {
      if (kind === "sh") {
        if (!code.includes("127.0.0.1:3000")) continue;
        const r = spawnSync("bash", ["-ec", code.replaceAll("127.0.0.1:3000", `127.0.0.1:${free}`).replaceAll("curl ", "curl -sSf ")], { cwd: place, encoding: "utf8" });
        console.log(r.stdout.slice(0, 160), r.stderr);
        if (r.status !== 0 || readFileSync(join(place, "copy.pdf"), "utf8") !== readFileSync(join(place, "statement.pdf"), "utf8")) fail(`${e.name}: the commands`);
      } else {
        const inPage = (to, init) => fetch(new URL(to, base), init);
        try {
          await new Function("fetch", `${code}; return send`)(inPage)(new File(["a scan"], "scan.txt", { type: "text/plain" }));
          const { address } = await (await inPage("/upload-address", { method: "POST" })).json();
          const asked = await fetch(address, { method: "OPTIONS", headers: { origin: "https://app.example.com", "access-control-request-method": "PUT", "access-control-request-headers": "content-type" } });
          if (asked.headers.get("access-control-allow-origin") !== "https://app.example.com") fail(`${e.name}: CORS ${asked.status}`);
          console.log("sent, and allowed for the page");
        } catch (x) { fail(`${e.name}: ${x.message}`); }
      }
    }
    server.kill();
    continue;
  }
  // The job says that it is safe to run twice.
  const again = /mailed before/.test(readFileSync(join(work, "src/bin", `${e.name}.rs`), "utf8"));
  for (let run = 0; run < (again ? 2 : 1); run++) {
    const r = spawnSync(bin(e.name), { cwd: place, encoding: "utf8", env });
    const out = r.stdout + r.stderr;
    console.log(out.trim());
    if (r.status !== 0) fail(e.name);
    if (again && out.includes("mailed before") !== (run === 1)) fail(`${e.name}: run ${run + 1}`);
    // A link that is printed must work, if the example stored the file.
    for (const [, put, link] of out.matchAll(/(PUT )?(http:\S+X-Amz-Signature=\w+)/g)) {
      const a = await fetch(link, put ? { method: "PUT", body: "x" } : {});
      console.log(`   the link: ${a.status} ${a.headers.get("content-disposition") ?? ""}`);
      const stored = await fetch(link, put ? { method: "PUT", body: "x" } : {});
      if (!stored.ok && /\.upload(_file)?\(/.test(readFileSync(join(work, "src/bin", `${e.name}.rs`), "utf8"))) fail(`${e.name}: the link gives ${a.status}`);
    }
  }
}
rmSync(work, { recursive: true, force: true });
rmSync(place, { recursive: true, force: true });
console.log(bad ? `\n${bad} failed` : `\nall ${examples.length} examples ok`);
process.exit(bad ? 1 : 0);
