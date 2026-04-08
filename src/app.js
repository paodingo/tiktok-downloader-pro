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