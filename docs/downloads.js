const repository = "https://github.com/riocandracdr/Whazzap";
async function resolveDownloads() {
  const response = await fetch("https://api.github.com/repos/riocandracdr/Whazzap/releases/latest");
  if (!response.ok) return;
  const release = await response.json();
  if (!/^v\d+\.\d+\.\d+$/.test(release.tag_name)) return;
  const base = "Whazzap-" + release.tag_name.slice(1) + "-x64";
  for (const link of document.querySelectorAll("[data-file]")) {
    const name = base + link.dataset.file;
    if (release.assets.some(asset => asset.name === name && asset.state === "uploaded")) {
      link.href = repository + "/releases/download/" + release.tag_name + "/" + name;
    }
  }
}
// Keep the latest-release page as a fallback when GitHub's API is unavailable.
resolveDownloads().catch(() => {});
