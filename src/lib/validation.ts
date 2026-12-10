const DISALLOWED_CHARS = new Set(["/", "\\", ":", "*", "?", '"', "<", ">", "|"]);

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
  if (s.startsWith(".") || s.endsWith(".")) {
    return "Cannot start or end with a dot.";
  }
  for (const ch of s) {
    if (DISALLOWED_CHARS.has(ch)) {
      return 'Cannot contain / \\ : * ? " < > |.';
    }
  }
  return null;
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
  if (!/^[A-Z0-9]+$/.test(upper)) {
    return "Use letters and digits only.";
  }
  if (upper.length < 2 || upper.length > 8) {
    return "Use 2 to 8 characters.";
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
  return null;
}

export function validateSubProjectName(raw: string): string | null {
  const { value, error } = sanitizeSpaces(raw);
  if (error) return error;
  if (value.length === 0) return "Enter a sub-project name.";
  if ([...value].length > 60) return "Use 60 characters or fewer.";
  return checkDisallowedFolderChars(value);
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

export function formatSubProjectFolderName(subId: string, name: string): string {
  const idClean = sanitizeSpaces(subId).value;
  const words = name
    .normalize("NFC")
    .trim()
    .split(/[ _]+/)
    .filter((w) => w.length > 0)
    .map(capitalizeWord)
    .join("_");
  return `${idClean}_${words}`;
}

export function formatProjectFolderName(projectId: string, abv: string): string {
  const idClean = sanitizeSpaces(projectId).value;
  const abvClean = sanitizeSpaces(abv).value.toUpperCase();
  return `${idClean}_${abvClean}`;
}

