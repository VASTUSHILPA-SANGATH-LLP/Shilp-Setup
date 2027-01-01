const DISALLOWED_CHARS = new Set(["/", "\\", ":", "*", "?", '"', "<", ">", "|"]);
const WINDOWS_RESERVED_NAMES = new Set([
  "CON", "PRN", "AUX", "NUL",
  "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
  "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
]);

function isWindowsReservedName(s: string): boolean {
  const base = s.split(".")[0].trim().toUpperCase();
  return WINDOWS_RESERVED_NAMES.has(base);
}

function hasControlChars(str: string): boolean {
  for (let i = 0; i < str.length; i += 1) {
    const code = str.charCodeAt(i);
    if (code < 0x20 || code === 0x7f || (code >= 0x80 && code <= 0x9f)) {
      return true;
    }
  }
  return false;
}

export function sanitizeSpaces(raw: string): { value: string; error: string | null } {
  const nfc = raw.normalize("NFC");
  if (hasControlChars(nfc)) {
    return { value: "", error: "Contains invalid characters." };
  }
  const collapsed = nfc
    .trim()
    .split(" ")
    .filter((part) => part.length > 0)
    .join(" ");
  return { value: collapsed, error: null };
}

function checkDisallowedFolderChars(s: string): string | null {
  if (s === "." || s === ".." || s.startsWith(".") || s.endsWith(".")) {
    return "Cannot start or end with a dot.";
  }
  for (const ch of s) {
    if (DISALLOWED_CHARS.has(ch)) {
      return 'Cannot contain / \\ : * ? " < > |.';
    }
  }
  if (isWindowsReservedName(s)) {
    return "That name is reserved by Windows.";
  }
  return null;
}

export function validateFolderSegment(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter a folder name.";
  if ([...value].length > 80) return "Use 80 characters or fewer.";
  return checkDisallowedFolderChars(value);
}

export function validateUserName(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter your name.";
  if ([...value].length > 40) return "Use 40 characters or fewer.";
  return checkDisallowedFolderChars(value);
}

export function validateProjectName(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter a project name.";
  if ([...value].length > 80) return "Use 80 characters or fewer.";
  return null;
}

export function validateAbv(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter an abbreviation.";
  const upper = value.toUpperCase();
  if (upper.startsWith(".") || upper.endsWith(".")) {
    return "Cannot start or end with a dot.";
  }
  if (!/^[A-Z0-9._-]+$/.test(upper)) {
    return "Use letters, digits, -, _, or . only.";
  }
  if (upper.length < 2 || upper.length > 8) {
    return "Use 2 to 8 characters.";
  }
  if (isWindowsReservedName(upper)) {
    return "That abbreviation is reserved by Windows.";
  }
  return null;
}

export function validateId(raw: string, emptyMsg: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return emptyMsg;
  if (!/^[A-Za-z0-9-]+$/.test(value)) {
    return "Use letters, digits, and hyphens only.";
  }
  if (value.length > 12) {
    return "Use 12 characters or fewer.";
  }
  if (isWindowsReservedName(value)) {
    return "That ID is reserved by Windows.";
  }
  return null;
}

export function validateSubProjectName(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter a sub-project name.";
  if ([...value].length > 60) return "Use 60 characters or fewer.";
  const charErr = checkDisallowedFolderChars(value);
  if (charErr) return charErr;
  const words = value.split(/[ _]+/).filter((w) => w.length > 0);
  if (words.length === 0) return "Enter a sub-project name.";
  return null;
}

function capitalizeWord(word: string): string {
  const chars = [...word];
  if (chars.length === 0) return "";
  return chars[0].toUpperCase() + chars.slice(1).join("");
}

export function capitalizeLiveWords(raw: string): string {
  return raw.replace(/(^|[\s_])([^\s_])/g, (_match, sep: string, first: string) => {
    return `${sep}${first.toUpperCase()}`;
  });
}

export function formatFolderWords(raw: string): string {
  return raw
    .normalize("NFC")
    .trim()
    .split(/[ _]+/)
    .filter((w) => w.length > 0)
    .map(capitalizeWord)
    .join("_");
}

export function formatSubProjectFolderName(subId: string, name: string): string {
  const idClean = sanitizeSpaces(subId).value;
  const words = formatFolderWords(name);
  return `${idClean}_${words}`;
}

export function formatProjectFolderName(projectId: string, abv: string): string {
  const idClean = sanitizeSpaces(projectId).value;
  const abvClean = sanitizeSpaces(abv).value.toUpperCase();
  return `${idClean}_${abvClean}`;
}
