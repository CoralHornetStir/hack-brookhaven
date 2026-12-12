// hack-brookhaven — state dump (c532-c1829b)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[c532-c1829b]", list.join(", ")));
// hqhd-9dbd
# n3wvym
