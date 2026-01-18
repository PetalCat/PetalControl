<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  let serverStatus = $state("Initializing...");
  let peerStatus = $state("Idle");
  let ipInput = $state("");

  async function updateStatus() {
    try {
      const status: [string, string] = await invoke("get_status");
      serverStatus = status[0];
      peerStatus = status[1];
    } catch (e) {
      console.error(e);
    }
  }

  async function connectPeer() {
    if (!ipInput) return;
    try {
      peerStatus = `Connecting to ${ipInput}...`;
      const res: string = await invoke("connect_peer", { address: ipInput });
      peerStatus = res;
      ipInput = ""; // Clear input on success
    } catch (e) {
      peerStatus = `Error: ${e}`;
    }
  }

  onMount(() => {
    // Initial fetch
    updateStatus();
    // Poll every 2s
    const interval = setInterval(updateStatus, 2000);
    return () => clearInterval(interval);
  });

  let layout = $state("None");

  async function updateLayout() {
    try {
      await invoke("set_peer_layout", { layout });
    } catch (e) {
      console.error(e);
    }
  }

  // Watch for layout changes
  $effect(() => {
    updateLayout();
  });
</script>

<main>
  <h1>Universal Control</h1>

  <div class="card">
    <div class="status-box">
      <div class="status-label">Local Server (Incoming)</div>
      <div class="status-val">{serverStatus}</div>
    </div>

    <div class="status-box">
      <div class="status-label">Peer Connection (Outgoing)</div>
      <div class="status-val">{peerStatus}</div>
    </div>

    <div class="status-box">
      <div class="status-label">Peer Layout</div>
      <select bind:value={layout} class="layout-select">
        <option value="None">None (Disabled)</option>
        <option value="Left">Peer is Left of Me</option>
        <option value="Right">Peer is Right of Me</option>
      </select>
    </div>

    <hr style="border-color: #444; margin: 20px 0;" />

    <div>
      <h3>Connect to Peer</h3>
      <p>Control another computer by entering its IP</p>

      <div class="input-group">
        <input
          type="text"
          placeholder="192.168.1.X:8000"
          bind:value={ipInput}
        />
        <button onclick={connectPeer}>Connect</button>
      </div>
    </div>
  </div>
</main>

<style>
  /* ... existing styles ... */
  .layout-select {
    width: 100%;
    padding: 10px;
    border-radius: 6px;
    background: #2a2a2a;
    color: white;
    border: 1px solid #444;
    margin-top: 5px;
    font-size: 1em;
  }

  h1 {
    font-size: 3.2em;
    line-height: 1.1;
  }
  button {
    border-radius: 8px;
    border: 1px solid transparent;
    padding: 0.6em 1.2em;
    font-size: 1em;
    font-weight: 500;
    font-family: inherit;
    background-color: #1a1a1a;
    cursor: pointer;
    transition: border-color 0.25s;
  }
  button:hover {
    border-color: #646cff;
  }
  input {
    padding: 0.6em;
    border-radius: 8px;
    border: 1px solid #ccc;
    background: #1a1a1a;
    color: white;
    margin-right: 10px;
    width: 250px;
  }
  .card {
    padding: 2em;
    background-color: #333;
    border-radius: 12px;
    margin-top: 20px;
  }
  .status-box {
    background: #1a1a1a;
    padding: 15px;
    border-radius: 8px;
    margin-bottom: 20px;
    text-align: left;
  }
  .status-label {
    font-size: 0.8em;
    text-transform: uppercase;
    color: #888;
    font-weight: bold;
  }
  .status-val {
    font-size: 1.1em;
    color: #646cff;
    font-weight: 500;
  }
  .input-group {
    display: flex;
    justify-content: center;
    align-items: center;
  }
</style>
