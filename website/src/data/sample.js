const day = 86400000;
const now = Date.now();
const MB = 1048576;

const e = (name, dir, cat, size, days) => ({
  name,
  lc: name.toLowerCase(),
  dir,
  dirLc: dir.toLowerCase(),
  cat,
  size,
  mtime: now - days * day
});

export const categories = ["Folders", "Documents", "Images", "Video", "Audio", "Archives", "Code", "Apps", "Other"];

export const sampleIndex = [
  e("report", "C:\\Users\\you\\Documents", "Folders", 0, 40),
  e("report.pdf", "C:\\Users\\you\\Documents\\report", "Documents", 1.8 * MB, 3),
  e("report_2025.xlsx", "C:\\Users\\you\\Documents", "Documents", 0.4 * MB, 12),
  e("Q3 report.docx", "C:\\Users\\you\\Documents\\Work", "Documents", 0.9 * MB, 21),
  e("yearly-report-draft.txt", "C:\\Users\\you\\Documents\\Work", "Documents", 0.02 * MB, 60),
  e("annualreport.pdf", "C:\\Users\\you\\Downloads", "Documents", 5.2 * MB, 140),
  e("report.rs", "C:\\Projects\\searchanything\\src", "Code", 0.03 * MB, 1),
  e("main.rs", "C:\\Projects\\searchanything\\src", "Code", 0.01 * MB, 0.2),
  e("search.rs", "C:\\Projects\\searchanything\\src", "Code", 0.02 * MB, 0.3),
  e("index.rs", "C:\\Projects\\searchanything\\src", "Code", 0.03 * MB, 0.5),
  e("Cargo.toml", "C:\\Projects\\searchanything", "Code", 0.001 * MB, 2),
  e("plugin.toml", "C:\\Projects\\searchanything\\plugins\\web-search", "Code", 0.001 * MB, 9),
  e("plugin.toml", "C:\\Projects\\searchanything\\plugins\\dev-tools", "Code", 0.001 * MB, 9),
  e("screenshot_2026-03-14.png", "C:\\Users\\you\\Pictures\\Screenshots", "Images", 0.8 * MB, 5),
  e("screenshot_2026-02-02.jpg", "C:\\Users\\you\\Pictures\\Screenshots", "Images", 1.2 * MB, 38),
  e("holiday-photo.jpg", "C:\\Users\\you\\Pictures", "Images", 4.1 * MB, 200),
  e("logo.svg", "C:\\Projects\\site\\assets", "Images", 0.004 * MB, 18),
  e("Pictures", "C:\\Users\\you", "Folders", 0, 1),
  e("Screenshots", "C:\\Users\\you\\Pictures", "Folders", 0, 5),
  e("setup-rust.exe", "C:\\Users\\you\\Downloads", "Apps", 14 * MB, 25),
  e("installer.msi", "C:\\Users\\you\\Downloads", "Apps", 68 * MB, 73),
  e("lofi-mix.mp3", "C:\\Users\\you\\Music", "Audio", 9.3 * MB, 90),
  e("podcast-episode-12.mp3", "C:\\Users\\you\\Music\\Podcasts", "Audio", 48 * MB, 8),
  e("demo-recording.mp4", "C:\\Users\\you\\Videos", "Video", 412 * MB, 6),
  e("conference-talk.mkv", "C:\\Users\\you\\Videos", "Video", 1380 * MB, 51),
  e("backup-2026.zip", "D:\\Backups", "Archives", 2240 * MB, 30),
  e("project-archive.7z", "D:\\Backups", "Archives", 310 * MB, 120),
  e("notes.md", "C:\\Users\\you\\Documents\\Notes", "Documents", 0.01 * MB, 0.1),
  e("pentest-checklist.md", "C:\\Users\\you\\Documents\\Notes", "Documents", 0.02 * MB, 14),
  e("meeting-notes.txt", "C:\\Users\\you\\Documents\\Notes", "Documents", 0.01 * MB, 4),
  e("budget.xlsx", "C:\\Users\\you\\Documents\\Finance", "Documents", 0.3 * MB, 17),
  e("resume.pdf", "C:\\Users\\you\\Documents", "Documents", 0.2 * MB, 66),
  e("Projects", "C:\\", "Folders", 0, 0.1),
  e("src", "C:\\Projects\\searchanything", "Folders", 0, 0.2),
  e("plugins", "C:\\Projects\\searchanything", "Folders", 0, 9),
  e("README.md", "C:\\Projects\\searchanything", "Documents", 0.01 * MB, 1),
  e("build.bat", "C:\\Projects\\searchanything", "Code", 0.001 * MB, 6),
  e("data.csv", "D:\\Datasets", "Documents", 22 * MB, 33),
  e("archive.log", "C:\\Windows\\Logs", "Documents", 3.5 * MB, 2),
  e("thumbs.db", "C:\\Users\\you\\Pictures", "Other", 0.1 * MB, 300),
  e("pagefile.sys", "C:\\", "Other", 1200 * MB, 1),
  e("installer-cache.msp", "C:\\Windows\\Installer", "Other", 620 * MB, 44),
  e("component-store.cab", "C:\\Windows\\WinSxS", "Archives", 940 * MB, 80),
  e("game-assets.pak", "C:\\Program Files\\Steam\\steamapps\\common", "Other", 1450 * MB, 19),
  e("site-dependencies.tar", "C:\\Projects\\site", "Archives", 410 * MB, 11)
];

const GB = 1073741824;

export const sampleDrives = [
  { root: "C:\\", label: "Windows", kind: "Fixed", total: 476 * GB, free: 41 * GB },
  { root: "D:\\", label: "Data", kind: "Fixed", total: 931 * GB, free: 612 * GB }
];
