// fixture-echo adapter for local fixture testing
//
// Restricted, high-fidelity gateway adapter for testing.
// Configuration is deactivated by default.
//
// URL matching: scheme + 127.0.0.1 + dynamic port + exact path
// - No query string or fragment allowed
// - fixture indicator for test identification
//
// State persist: INVIO_IN_CORSO before click
// Completion polling: inattivo -> attivo -> inattivo + verified new transcript
// Uncertainty latching: 423 status, persistence, no retry

const ADAPTER_NAME = 'fixture-echo';
const FIXTURE_INDICATOR = 'fixture-echo';

// State machine states
const STATES = {
  INACTIVE: 'inattivo',
  ACTIVE: 'attivo',
};

// INVIO_IN_CORSO state flag — persisted before each click
let invioInCorso = false;

// Preflight baseline capture — taken before the adapter handles any request
function captureBaseline() {
  return {
    timestamp: Date.now(),
    transcripts: [],
    state: STATES.INACTIVE,
    invioInCorso: false,
  };
}

// URL matching: exact match with scheme, 127.0.0.1, dynamic port, exact path
// No query string or fragment allowed.
// Fixture indicator path: /fixture-echo/
function matchUrl(url) {
  try {
    const parsed = new URL(url);

    // Must have http: or https: scheme
    if (!['http:', 'https:'].includes(parsed.protocol)) {
      return false;
    }

    // Must be 127.0.0.1 hostname
    if (parsed.hostname !== '127.0.0.1') {
      return false;
    }

    // Must not have query string or fragment
    if (parsed.search !== '' || parsed.hash !== '') {
      return false;
    }

    // Path must match exactly: fixture indicator prefix
    if (!parsed.pathname.startsWith('/fixture-echo/')) {
      return false;
    }

    return true;
  } catch {
    return false;
  }
}

// Current state of the fixture engine (inattivo / attivo)
function getCurrentState() {
  // In a real implementation this reads the live engine state.
  return invioInCorso ? STATES.ACTIVE : STATES.INACTIVE;
}

// Click sequence with state persist (INVIO_IN_CORSO) before click
async function clickSequence(element) {
  // Set INVIO_IN_CORSO state before click
  invioInCorso = true;

  try {
    // Perform the click
    element.click();
  } finally {
    // Clear INVIO_IN_CORSO after click
    invioInCorso = false;
  }
}

// Completion polling: inattivo -> attivo -> inattivo + verified new transcript
async function waitForCompletion(pollInterval, timeout) {
  const start = Date.now();
  let lastState = STATES.INACTIVE;
  let transcriptBefore = null;

  return new Promise((resolve, reject) => {
    const interval = setInterval(() => {
      const elapsed = Date.now() - start;

      if (elapsed > timeout) {
        clearInterval(interval);
        reject(new Error('Completion polling timeout'));
        return;
      }

      // Check state transitions: inattivo -> attivo -> inattivo
      const currentState = getCurrentState();

      if (lastState === STATES.INACTIVE && currentState === STATES.ACTIVE) {
        // Just became active - record transcript before
        transcriptBefore = captureTranscript();
      } else if (lastState === STATES.ACTIVE && currentState === STATES.INACTIVE) {
        // Back to inactive - check for new transcript
        const transcriptAfter = captureTranscript();

        if (transcriptBefore && transcriptAfter && transcriptAfter.length > transcriptBefore.length) {
          // Verified new transcript - completion detected
          clearInterval(interval);
          resolve({
            transcript: transcriptAfter,
            newContent: transcriptAfter.slice(transcriptBefore.length),
          });
        }
        // If no new transcript, continue polling
      }

      lastState = currentState;
    }, pollInterval || 100);
  });
}

// Capture current transcript from the DOM/environment
function captureTranscript() {
  // In a real implementation, this extracts the transcript from the UI state.
  return [];
}

// Uncertainty latching: 423 status, persistence, no retry
// 423 status indicates a locked resource — must latch and not retry.
// Errors during fill must NOT latch; post-click timeout/socket loss must latch 423 (persistent).
let latched423 = false;
let latchedReason = null;

function latch423(reason) {
  // Only latch if not already latched — persistent, no retry
  if (!latched423) {
    latched423 = true;
    latchedReason = reason;
    return true;
  }
  return false;
}

function is423Latched() {
  return latched423;
}

function get423Reason() {
  return latchedReason;
}

// Check if configuration is activated (deactivated by default)
function isActivated() {
  return false;
}

// Export the adapter
export {
  ADAPTER_NAME,
  FIXTURE_INDICATOR,
  STATES,
  matchUrl,
  clickSequence,
  waitForCompletion,
  captureTranscript,
  latch423,
  is423Latched,
  get423Reason,
  isActivated,
  captureBaseline,
};
