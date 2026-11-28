// Builds the same .reg patch as `debloatx export`, in the browser. Nothing is sent anywhere:
// the page reads data/catalog.json, the person ticks tweaks, and the file is made locally.
//
// The functions at the top are pure, so site/test/ can run them under Node and compare the
// output with the patch files the Rust program writes.

const HEADER = "Windows Registry Editor Version 5.00";

const HIVE_ROOTS = {
  CurrentUser: "HKEY_CURRENT_USER",
  LocalMachine: "HKEY_LOCAL_MACHINE",
};

/** Value names escape backslashes and double quotes, the same as the Rust code. */
export function escapeName(name) {
  return name.replaceAll("\\", "\\\\").replaceAll('"', '\\"');
}

/** The .reg text that sets every tweak to its target value. Apps become comments. */
export function regText(tweaks) {
  const lines = [HEADER];
  let section = null;

  const enter = (hive, key) => {
    const header = `[${HIVE_ROOTS[hive]}\\${key}]`;
    if (section !== header) {
      lines.push("", header);
      section = header;
    }
  };

  for (const tweak of tweaks) {
    const action = tweak.action;
    if (action.type === "dword") {
      enter(action.hive, action.key);
      const value = action.value.toString(16).padStart(8, "0");
      lines.push(`"${escapeName(action.name)}"=dword:${value}`);
    } else if (action.type === "remove_app") {
      lines.push(
        `; ${tweak.id} removes ${action.package}, run \`debloatx apply ${tweak.id}\` to remove it`
      );
    }
  }

  return lines.join("\r\n") + "\r\n";
}

/** regedit saves files as UTF-16LE with a byte order mark. This does the same. */
export function encodeUtf16Le(text) {
  const bytes = new Uint8Array(2 + text.length * 2);
  bytes[0] = 0xff;
  bytes[1] = 0xfe;
  for (let i = 0; i < text.length; i++) {
    const unit = text.charCodeAt(i);
    bytes[2 + i * 2] = unit & 0xff;
    bytes[3 + i * 2] = unit >> 8;
  }
  return bytes;
}

/** The tweaks in a preset, in catalog order. `safe` and `all` match the command line. */
export function presetTweaks(tweaks, preset) {
  if (preset === "all") return tweaks;
  if (preset === "safe") return tweaks.filter((t) => t.level === "safe");
  return [];
}

/** The tweaks whose ids are ticked, in catalog order. */
export function selectedTweaks(tweaks, ids) {
  const wanted = new Set(ids);
  return tweaks.filter((t) => wanted.has(t.id));
}

// ---- The page -------------------------------------------------------------------------------

if (typeof document !== "undefined") {
  const CATEGORY_TITLES = {
    privacy: "Privacy",
    ai: "AI",
    ui: "Explorer and taskbar",
    apps: "Bundled apps",
  };

  const state = { tweaks: [], selected: new Set() };

  const preview = document.getElementById("preview");
  const count = document.getElementById("count");
  const list = document.getElementById("tweaks");

  function refresh() {
    const chosen = selectedTweaks(state.tweaks, [...state.selected]);
    preview.textContent = regText(chosen);
    count.textContent = `${chosen.length} selected`;
    document.getElementById("download").disabled = chosen.length === 0;
  }

  function render() {
    list.replaceChildren();
    for (const category of Object.keys(CATEGORY_TITLES)) {
      const items = state.tweaks.filter((t) => t.category === category);
      if (items.length === 0) continue;

      const heading = document.createElement("h3");
      heading.textContent = CATEGORY_TITLES[category];
      list.append(heading);

      for (const tweak of items) {
        const label = document.createElement("label");
        label.className = "tweak";
        const box = document.createElement("input");
        box.type = "checkbox";
        box.checked = state.selected.has(tweak.id);
        box.addEventListener("change", () => {
          if (box.checked) state.selected.add(tweak.id);
          else state.selected.delete(tweak.id);
          refresh();
        });
        const text = document.createElement("span");
        text.textContent = tweak.title;
        const level = document.createElement("small");
        level.textContent = tweak.level === "advanced" ? "advanced" : "";
        label.append(box, text, level);
        list.append(label);
      }
    }
  }

  function choosePreset(preset) {
    state.selected = new Set(presetTweaks(state.tweaks, preset).map((t) => t.id));
    render();
    refresh();
  }

  function download() {
    const chosen = selectedTweaks(state.tweaks, [...state.selected]);
    const blob = new Blob([encodeUtf16Le(regText(chosen))], {
      type: "application/octet-stream",
    });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "debloatx-selection.reg";
    link.click();
    URL.revokeObjectURL(link.href);
  }

  document.getElementById("preset-safe").addEventListener("click", () => choosePreset("safe"));
  document.getElementById("preset-none").addEventListener("click", () => choosePreset("none"));
  document.getElementById("download").addEventListener("click", download);

  fetch("data/catalog.json")
    .then((response) => {
      if (!response.ok) throw new Error(`catalog request failed: ${response.status}`);
      return response.json();
    })
    .then((tweaks) => {
      state.tweaks = tweaks;
      choosePreset("safe");
    })
    .catch((error) => {
      count.textContent = `could not load the tweak list: ${error.message}`;
    });
}
