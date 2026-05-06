import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

function App() {
  const [vaultPath, setVaultPath] = useState("");
  const [isUnlocked, setIsUnlocked] = useState(false);
  const [searchInput, setSearchInput] = useState("");
  const [currentEntry, setCurrentEntry] = useState<{
    name: string;
    content: string;
  } | null>(null);

  async function handleOpenVault() {
    // 实际产品中应使用 Tauri 对话框，此处简化
    const path = prompt("请输入 .vvault 文件路径:");
    const password = prompt("主密码:");
    if (path && password) {
      try {
        await invoke("open_vault", { path, password });
        setVaultPath(path);
        setIsUnlocked(true);
      } catch (e) {
        alert("打开失败");
      }
    }
  }

  async function handleSearch() {
    if (!searchInput) return;
    try {
      const content = await invoke<string>("get_entry", { name: searchInput });
      setCurrentEntry({ name: searchInput, content });
    } catch {
      setCurrentEntry(null);
      // 静默失败，不提示任何信息
    }
    setSearchInput("");
  }

  async function handleAddEntry() {
    const name = prompt("条目标识符:");
    const data = prompt("内容:");
    if (name && data) {
      await invoke("add_entry", { name, data });
    }
  }

  return (
    <div style={{ minHeight: "100vh", padding: 20 }}>
      <h1>VoidVault</h1>
      {!isUnlocked ? (
        <button onClick={handleOpenVault}>挂载本地文件</button>
      ) : (
        <>
          <input
            type="text"
            value={searchInput}
            onChange={(e) => setSearchInput(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleSearch()}
            placeholder="输入记忆碎片..."
            style={{
              width: "100%",
              padding: 12,
              background: "#222",
              border: "none",
              color: "#fff",
              fontSize: 16,
              borderRadius: 4,
            }}
            autoFocus
          />
          {currentEntry && (
            <div
              style={{
                marginTop: 20,
                padding: 16,
                background: "#1a1a1a",
                borderRadius: 4,
              }}
            >
              <h3>{currentEntry.name}</h3>
              <pre>{currentEntry.content}</pre>
              <button onClick={() => setCurrentEntry(null)}>关闭</button>
            </div>
          )}
          <div style={{ marginTop: 20 }}>
            <button onClick={handleAddEntry}>➕ 添加新记忆</button>
            <button onClick={() => setIsUnlocked(false)}>卸载</button>
          </div>
        </>
      )}
    </div>
  );
}

export default App;