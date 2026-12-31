// Installs the app on Windows from the file people download, opens it, uses it and fails when something does
// not work. The other tests run the code; this one runs the installer.
//
// WebView2 is told to listen on a local port, so the script can read the page and press its buttons.
//
// A small stand-in answers for Ollama, so documents are read and questions are asked without a real model.
//
// Usage: node scripts/windows-check.mjs setup.exe|package.msi [picture.png]

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const NAME = "Lumora Vault";
const PROGRAM = "lumora-vault-app.exe";
const PORT = 9222;

// Replaces Ollama: one word of each text decides its place, so the passage with the same word is found again.
const TOPICS = ["leave", "salary", "office"];
const ollama = createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const body = chunks.length ? JSON.parse(Buffer.concat(chunks)) : {};
  const vector = (text) => [...TOPICS.map((topic) => (text.toLowerCase().includes(topic) ? 1 : 0)), 0.1];
  const answers = {
    "/api/tags": () => ({ models: [{ name: "qwen3:8b", size: 1 }, { name: "nomic-embed-text:latest", size: 1 }] }),
    "/api/embed": () => ({ embeddings: [body.input].flat().map(vector) }),
    "/api/chat": () => ({ message: { role: "assistant", content: "You have 14 days of leave [1]." }, done: true }),
  };
  const answer = answers[request.url];
  response.writeHead(answer ? 200 : 404).end(JSON.stringify(answer ? answer() : { error: "unknown" }) + "\n");
});

const [installer, picture = "windows-check.png"] = process.argv.slice(2);
assert(installer, "give the path of the installer");

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

async function until(what, seconds, check) {
  const end = Date.now() + seconds * 1000;
  let last;
  while (Date.now() < end) {
    try {
      last = await check();
      if (last) return last;
    } catch (error) {
      last = error.message;
    }
    await sleep(250);
  }
  throw new Error(`${what}: not within ${seconds} seconds (last answer: ${last})`);
}

const powershell = (command) =>
  execFileSync("powershell", ["-NoProfile", "-Command", command], { encoding: "utf8" }).trim();

// The WebView2 processes of the app, with the arguments they were started with.
const browsers = () =>
  powershell(
    `Get-CimInstance Win32_Process -Filter "name='msedgewebview2.exe'" | ForEach-Object { $_.CommandLine } | Where-Object { $_ -like '*com.lumora*' }`,
  );

// Reads the command lines of the browser that people use, not of the web view inside the app.
const visited = () =>
  powershell(`Get-CimInstance Win32_Process -Filter "name='msedge.exe'" | ForEach-Object { $_.CommandLine }`);

function install(file) {
  if (file.toLowerCase().endsWith(".msi")) execFileSync("msiexec", ["/i", file, "/qn", "/norestart"]);
  else execFileSync(file, ["/S"]);
  const places = [process.env.LOCALAPPDATA, process.env.ProgramFiles].map((root) => join(root, NAME, PROGRAM));
  const program = places.find(existsSync);
  assert(program, `installed, but not in ${places.join(" or ")}`);
  return program;
}

async function open(program) {
  const env = { ...process.env, LUMORA_VAULT_OLLAMA_URL: `http://127.0.0.1:${ollama.address().port}` };
  const app = spawn(program, [], { env, stdio: "ignore" });
  const title = await until("the window", 30, () => {
    assert(app.exitCode === null, `the app stopped by itself with code ${app.exitCode}`);
    return powershell(`(Get-Process -Id ${app.pid}).MainWindowTitle`);
  });
  assert.equal(title, NAME);
  return app;
}

// Asks the window to close, as its close button does.
async function close(app) {
  execFileSync("taskkill", ["/PID", String(app.pid)]);
  await until("closing the window", 15, () => app.exitCode !== null);
  // A new window with other arguments cannot join a WebView2 that is still closing.
  await until("closing WebView2", 15, () => browsers() === "");
}

// Answers the folder dialog of Windows as a person does: fills in the path and presses the button.
function answerDialog(app, path) {
  powershell(`
    $ErrorActionPreference = 'Stop'
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $element = [System.Windows.Automation.AutomationElement]
    $scope = [System.Windows.Automation.TreeScope]
    function Where-Is($property, $value) { New-Object System.Windows.Automation.PropertyCondition($property, $value) }
    function Find($from, $where, $condition) {
      foreach ($try in 1..60) {
        $found = $from.FindFirst($where, $condition)
        if ($found) { return $found }
        Start-Sleep -Milliseconds 250
      }
      $seen = $element::RootElement.FindAll($scope::Children, [System.Windows.Automation.Condition]::TrueCondition)
      throw "not found among: $(($seen | ForEach-Object { "$($_.Current.ProcessId) $($_.Current.ClassName) '$($_.Current.Name)'" }) -join '; ')"
    }
    $own = Where-Is $element::ProcessIdProperty ${app.pid}
    $kind = Where-Is $element::ClassNameProperty '#32770'
    $dialog = Find $element::RootElement $scope::Children (New-Object System.Windows.Automation.AndCondition($own, $kind))
    $field = Find $dialog $scope::Descendants (Where-Is $element::AutomationIdProperty '1152')
    $user32 = Add-Type -PassThru -Name User32 -Namespace Check -MemberDefinition '
      [DllImport("user32.dll", CharSet = CharSet.Unicode)]
      public static extern IntPtr SendMessage(IntPtr window, int message, IntPtr number, string text);
      [DllImport("user32.dll")]
      public static extern bool PostMessage(IntPtr window, int message, IntPtr number, IntPtr more);
      [DllImport("user32.dll")]
      public static extern IntPtr GetDlgItem(IntPtr dialog, int id);
      [DllImport("user32.dll")]
      public static extern bool IsWindow(IntPtr window);'
    $WM_SETTEXT = 0x000C; $BM_CLICK = 0x00F5; $OK = 1
    $box = [IntPtr]$dialog.Current.NativeWindowHandle
    $edit = [IntPtr]$field.Current.NativeWindowHandle
    # The dialog overwrites the path when it is still filling itself in, so try until it closes.
    foreach ($try in 1..10) {
      [void]$user32::SendMessage($edit, $WM_SETTEXT, 0, '${path}')
      [void]$user32::PostMessage($user32::GetDlgItem($box, $OK), $BM_CLICK, 0, 0)
      Start-Sleep -Seconds 1
      if (-not $user32::IsWindow($box)) { exit 0 }
    }
    $parts = $dialog.FindAll($scope::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    throw "the dialog stays open: $(($parts | ForEach-Object { "$($_.Current.AutomationId) $($_.Current.ClassName) '$($_.Current.Name)'" }) -join '; ')"
  `);
}

async function connect() {
  const target = await until("the page", 30, async () => {
    const targets = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
    return targets.find((target) => target.type === "page");
  }).catch((error) => {
    console.log(`WebView2 runs as:\n${browsers()}`);
    throw error;
  });
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => Object.assign(socket, { onopen: done, onerror: fail }));
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message);
    waiting.delete(message.id);
  };
  let id = 0;
  const send = async (method, params = {}) => {
    const answer = await new Promise((done) => {
      waiting.set(++id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
    assert(!answer.error, answer.error?.message);
    return answer.result;
  };
  return {
    // Runs a function inside the page.
    async run(code, ...args) {
      const expression = `(${code})(...${JSON.stringify(args)})`;
      const { result, exceptionDetails } = await send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      assert(!exceptionDetails, exceptionDetails?.exception?.description ?? JSON.stringify(result?.value));
      return result.value;
    },
    async photograph(file) {
      writeFileSync(file, Buffer.from((await send("Page.captureScreenshot")).data, "base64"));
    },
  };
}

const text = (page) => page.run(() => document.body.innerText);

const press = (page, selector, label) =>
  until(`the button "${label}"`, 10, () =>
    page.run(
      (selector, label) => {
        const button = [...document.querySelectorAll(selector)].find((b) => b.textContent.trim() === label && !b.disabled);
        button?.click();
        return Boolean(button);
      },
      selector,
      label,
    ),
  );

const type = (page, selector, value) =>
  page.run(
    (selector, value) => {
      const field = document.querySelector(selector);
      field.value = value;
      field.dispatchEvent(new Event(field.matches("select") ? "change" : "input", { bubbles: true }));
    },
    selector,
    value,
  );

const COLLECTION = "Sổ tay công ty";

async function use(app, page) {
  await until("Ollama connected", 15, async () => (await text(page)).includes("Ollama connected"));

  // Spaces and Vietnamese letters, as in real folder names.
  const folder = join(mkdtempSync(join(tmpdir(), "check-")), "Tài liệu của tôi");
  mkdirSync(folder);
  writeFileSync(join(folder, "Nghỉ phép.md"), "# Leave\n\nEveryone has 14 days of paid leave a year.\n");
  writeFileSync(join(folder, "Lương.txt"), "The salary is paid on the 25th of each month.\n");

  await press(page, ".nav-item", "Collections");
  await type(page, "#new-collection", COLLECTION);
  await press(page, "button", "Create");
  await until("the new collection", 10, async () => (await text(page)).includes(COLLECTION));
  await page.run(() => document.querySelector(".collection-card").click());
  console.log("A collection was created.");

  await press(page, "button", "Add folder");
  answerDialog(app, folder);
  await until("reading the folder", 60, async () => (await text(page)).includes("2 documents · 2 passages"));
  // The panel is built anew when the counts change, so look again after the list has been refreshed.
  await sleep(1000);
  const shown = await text(page);
  assert.ok(shown.includes("Done: 2 added"), "the report of the reading stays on the screen");
  assert.ok(shown.includes(realpathSync.native(folder)) && !shown.includes("\\\\?\\"), "paths are shown as people know them");
  console.log("A Markdown and a text file were read into it.");

  await press(page, ".nav-item", "Ask");
  await until("the collection in the list", 10, () =>
    page.run((name) => {
      const select = document.querySelector(".chat-header select");
      const option = [...select.options].find((option) => option.textContent === name);
      if (!option) return false;
      select.value = option.value;
      select.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    }, COLLECTION),
  );
  await type(page, "#question", "How many days of leave do I have?");
  await press(page, ".composer button", "Send");
  await until("the answer", 60, async () => (await text(page)).includes("You have 14 days of leave"));
  const source = await until("the source", 10, () => page.run(() => document.querySelector(".citations .chip")?.textContent));
  await page.run(() => document.querySelector(".citations .chip").click());
  await until("the passage", 10, async () => (await text(page)).includes("14 days of paid leave a year"));
  await page.photograph(picture);
  console.log(`A question was answered with its source: ${source}`);

  await press(page, ".nav-item", "Settings");
  await press(page, "button", "Support the project");
  await until("the sponsor page in the browser", 30, () => visited().includes("https://github.com/sponsors/TrungPQ15"));
  console.log("The support button opened the sponsor page in the browser.");
}

await new Promise((done) => ollama.listen(0, "127.0.0.1", done));
const program = install(resolve(installer));
console.log(`Installed: ${program}`);

// First exactly as a user opens it.
await close(await open(program));
console.log("The app opened its window and closed again.");

// The environment variable with the same purpose is ignored for programs that run as administrator, as on CI.
const POLICY = "HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
execFileSync("reg", ["add", POLICY, "/v", PROGRAM, "/d", `--remote-debugging-port=${PORT}`, "/f"]);
const app = await open(program);
try {
  const page = await connect();
  try {
    // A wrong content security policy leaves an empty page in a normal window.
    await until("the interface", 30, async () => (await text(page)).includes("Ask your documents"));
    console.log("The interface is shown.");
    await use(app, page);
  } catch (error) {
    await page.photograph(picture);
    throw error;
  }
  await close(app);

  // What was saved is still there the next time.
  const again = await open(program);
  const reopened = await connect();
  await until("the saved collection", 20, async () =>
    reopened.run((name) => document.querySelector(".chat-header select")?.innerText.includes(name), COLLECTION),
  );
  console.log("After opening the app again, the collection is still there.");
  await close(again);
} finally {
  app.kill();
  execFileSync("reg", ["delete", POLICY, "/v", PROGRAM, "/f"]);
}
console.log(`${NAME} works on this computer.`);
process.exit(0);
