// ============================================
// Tauri API Integration Layer
// ============================================

// Get Tauri runtime
const { invoke } = window.__TAURI__.core;

// ============================================
// Auth Module
// ============================================

/**
 * Get machine code for activation
 * @returns {Promise<string>} Machine code
 */
async function getMachineCode() {
    try {
        return await invoke('get_machine_code');
    } catch (error) {
        console.error('Failed to get machine code:', error);
        throw error;
    }
}

/**
 * Activate with license code
 * @param {string} activationCode - License code
 * @returns {Promise<boolean>} Activation success
 */
async function activate(activationCode) {
    try {
        return await invoke('activate', { activationCode });
    } catch (error) {
        console.error('Failed to activate:', error);
        throw error;
    }
}

/**
 * Check activation status
 * @returns {Promise<Object>} Activation info
 */
async function checkActivation() {
    try {
        return await invoke('check_activation');
    } catch (error) {
        console.error('Failed to check activation:', error);
        throw error;
    }
}

// ============================================
// TikTok Module
// ============================================

/**
 * Parse video from URL
 * @param {string} url - TikTok video URL
 * @returns {Promise<Object>} Video info
 */
async function parseVideo(url) {
    try {
        return await invoke('parse_video', { url });
    } catch (error) {
        console.error('Failed to parse video:', error);
        throw error;
    }
}

/**
 * Get user info
 * @param {string} username - TikTok username
 * @returns {Promise<Object>} User info
 */
async function getUserInfo(username) {
    try {
        return await invoke('get_user_info', { username });
    } catch (error) {
        console.error('Failed to get user info:', error);
        throw error;
    }
}

/**
 * Check if user is live
 * @param {string} userId - TikTok user ID
 * @returns {Promise<boolean>} Is live
 */
async function checkLiveStatus(userId) {
    try {
        return await invoke('check_live_status', { userId });
    } catch (error) {
        console.error('Failed to check live status:', error);
        throw error;
    }
}

// ============================================
// Download Module
// ============================================

/**
 * Download single video
 * @param {string} url - Video URL
 * @param {string} videoId - Video ID
 * @param {string} title - Video title
 * @param {string} savePath - Save directory
 * @returns {Promise<string>} File path
 */
async function downloadVideo(url, videoId, title, savePath) {
    try {
        return await invoke('download_video', { url, videoId, title, savePath });
    } catch (error) {
        console.error('Failed to download video:', error);
        throw error;
    }
}

/**
 * Batch download videos
 * @param {string[]} urls - Array of video URLs
 * @param {string} savePath - Save directory
 * @returns {Promise<string[]>} Array of file paths
 */
async function batchDownload(urls, savePath) {
    try {
        return await invoke('batch_download', { urls, savePath });
    } catch (error) {
        console.error('Failed to batch download:', error);
        throw error;
    }
}

// ============================================
// Recorder Module
// ============================================

/**
 * Start recording
 * @param {string} userId - User ID
 * @param {string} liveUrl - Live stream URL
 * @param {string} savePath - Save directory
 * @param {number} maxDuration - Max duration in seconds (0 = unlimited)
 */
async function startRecording(userId, liveUrl, savePath, maxDuration) {
    try {
        return await invoke('start_recording', { userId, liveUrl, savePath, maxDuration });
    } catch (error) {
        console.error('Failed to start recording:', error);
        throw error;
    }
}

/**
 * Stop recording
 * @param {string} userId - User ID
 */
async function stopRecording(userId) {
    try {
        return await invoke('stop_recording', { userId });
    } catch (error) {
        console.error('Failed to stop recording:', error);
        throw error;
    }
}

/**
 * Get recording status
 * @returns {Promise<Object[]>} Array of recording statuses
 */
async function getRecordingStatus() {
    try {
        return await invoke('get_recording_status');
    } catch (error) {
        console.error('Failed to get recording status:', error);
        throw error;
    }
}

// ============================================
// Config Module
// ============================================

/**
 * Get app config
 * @returns {Promise<Object>} App config
 */
async function getConfig() {
    try {
        return await invoke('get_config');
    } catch (error) {
        console.error('Failed to get config:', error);
        throw error;
    }
}

/**
 * Save app config
 * @param {Object} config - App config
 */
async function saveConfig(config) {
    try {
        return await invoke('save_config', { config });
    } catch (error) {
        console.error('Failed to save config:', error);
        throw error;
    }
}

/**
 * Get monitor list
 * @returns {Promise<Object[]>} Array of monitored users
 */
async function getMonitorList() {
    try {
        return await invoke('get_monitor_list');
    } catch (error) {
        console.error('Failed to get monitor list:', error);
        throw error;
    }
}

/**
 * Save monitor list
 * @param {Object[]} list - Array of monitored users
 */
async function saveMonitorList(list) {
    try {
        return await invoke('save_monitor_list', { list });
    } catch (error) {
        console.error('Failed to save monitor list:', error);
        throw error;
    }
}

// Export all functions
window.tiktokApp = {
    // Auth
    getMachineCode,
    activate,
    checkActivation,
    // TikTok
    parseVideo,
    getUserInfo,
    checkLiveStatus,
    // Download
    downloadVideo,
    batchDownload,
    // Recorder
    startRecording,
    stopRecording,
    getRecordingStatus,
    // Config
    getConfig,
    saveConfig,
    getMonitorList,
    saveMonitorList,
};

// TikTok Downloader Pro - Frontend Application

// Initialize application when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  initializeNavigation();
  initializeCheckboxes();
  initializeButtons();
});

/**
 * Initialize navigation between views
 */
function initializeNavigation() {
  const navItems = document.querySelectorAll('.nav-item');

  navItems.forEach(item => {
    item.addEventListener('click', () => {
      const viewName = item.dataset.view;
      if (viewName) {
        showView(viewName);
      }
    });
  });
}

/**
 * Show specific view and update navigation state
 */
function showView(viewName) {
  // Hide all views
  document.querySelectorAll('.view').forEach(v => {
    v.classList.remove('active');
  });

  // Show selected view
  const targetView = document.getElementById('view-' + viewName);
  if (targetView) {
    targetView.classList.add('active');
  }

  // Update nav
  document.querySelectorAll('.nav-item').forEach(item => {
    item.classList.remove('active');
    if (item.dataset.view === viewName) {
      item.classList.add('active');
    }
  });
}

/**
 * Initialize checkbox interactions
 */
function initializeCheckboxes() {
  const checkboxes = document.querySelectorAll('.checkbox');

  checkboxes.forEach(checkbox => {
    checkbox.addEventListener('click', () => {
      checkbox.classList.toggle('checked');
    });
  });
}

/**
 * Initialize button interactions
 */
function initializeButtons() {
  // Checkbox toggle on list items
  const listItems = document.querySelectorAll('.list-item');
  listItems.forEach(item => {
    const checkbox = item.querySelector('.checkbox');
    if (checkbox) {
      item.addEventListener('click', (e) => {
        // Don't toggle if clicking on buttons
        if (!e.target.closest('.action-btns') && !e.target.closest('button')) {
          checkbox.classList.toggle('checked');
        }
      });
    }
  });

  // Add user form button
  const addUserBtn = document.querySelector('.add-user-form .btn-primary');
  if (addUserBtn) {
    addUserBtn.addEventListener('click', () => {
      const input = document.querySelector('.add-user-form input');
      if (input && input.value.trim()) {
        addUserToMonitorList(input.value.trim());
        input.value = '';
      }
    });
  }

  // Parse button in download view
  const parseBtn = document.querySelector('.link-input-row .btn-primary');
  if (parseBtn) {
    parseBtn.addEventListener('click', () => {
      const input = document.querySelector('.link-input-row input');
      if (input && input.value.trim()) {
        parseVideoLink(input.value.trim());
      }
    });
  }
}

/**
 * Add user to monitor list
 */
function addUserToMonitorList(userId) {
  console.log('Adding user to monitor list:', userId);

  // Create new list item
  const monitorList = document.querySelector('.monitor-list');
  if (!monitorList) return;

  const listItem = document.createElement('div');
  listItem.className = 'list-item';

  // Use safe DOM creation to prevent XSS
  const checkbox = document.createElement('div');
  checkbox.className = 'checkbox checked';

  const userCell = document.createElement('div');
  userCell.className = 'user-cell';

  const avatar = document.createElement('div');
  avatar.className = 'avatar';
  avatar.textContent = userId.charAt(0).toUpperCase();

  const userInfo = document.createElement('div');
  userInfo.className = 'user-info';

  const userName = document.createElement('span');
  userName.className = 'user-name';
  userName.textContent = userId;

  const userIdSpan = document.createElement('span');
  userIdSpan.className = 'user-id';
  userIdSpan.textContent = userId;

  userInfo.appendChild(userName);
  userInfo.appendChild(userIdSpan);
  userCell.appendChild(avatar);
  userCell.appendChild(userInfo);

  const statusDiv = document.createElement('div');
  const statusBadge = document.createElement('span');
  statusBadge.className = 'status-badge offline';
  statusBadge.innerHTML = '<span class="status-dot"></span>未开播';
  statusDiv.appendChild(statusBadge);

  const durationBadge1 = document.createElement('div');
  durationBadge1.className = 'duration-badge';
  durationBadge1.textContent = '不限';

  const durationBadge2 = document.createElement('div');
  durationBadge2.className = 'duration-badge';
  durationBadge2.textContent = '--:--';

  const actionBtns = document.createElement('div');
  actionBtns.className = 'action-btns';
  actionBtns.innerHTML = `
    <button class="btn-icon">▶️</button>
    <button class="btn-icon">🔄</button>
    <button class="btn-icon">🗑️</button>
  `;

  listItem.appendChild(checkbox);
  listItem.appendChild(userCell);
  listItem.appendChild(statusDiv);
  listItem.appendChild(durationBadge1);
  listItem.appendChild(durationBadge2);
  listItem.appendChild(actionBtns);

  // Initialize checkbox and buttons for new item
  const checkboxEl = listItem.querySelector('.checkbox');
  checkboxEl.addEventListener('click', () => {
    checkboxEl.classList.toggle('checked');
  });

  monitorList.appendChild(listItem);
  updateStats();
}

/**
 * Parse video link
 */
function parseVideoLink(link) {
  console.log('Parsing video link:', link);

  // Show parsing feedback
  const parseBtn = document.querySelector('.link-input-row .btn-primary');
  if (parseBtn) {
    const originalText = parseBtn.textContent;
    parseBtn.textContent = '解析中...';
    parseBtn.disabled = true;

    setTimeout(() => {
      parseBtn.textContent = originalText;
      parseBtn.disabled = false;
    }, 2000);
  }
}

/**
 * Update statistics
 */
function updateStats() {
  const listItems = document.querySelectorAll('.list-item');
  const recordingCount = document.querySelectorAll('.list-item .status-badge.live').length;
  const offlineCount = document.querySelectorAll('.list-item .status-badge.offline').length;

  // Update stat values if they exist
  const statValues = document.querySelectorAll('.stat-value');
  if (statValues[0]) statValues[0].textContent = recordingCount;
  if (statValues[2]) statValues[2].textContent = offlineCount;
  if (statValues[3]) statValues[3].textContent = listItems.length;
}

// Export functions for potential Tauri integration
window.TikTokApp = {
  showView,
  addUserToMonitorList,
  parseVideoLink,
  updateStats
};