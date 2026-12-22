// The six tools every voice service is offered.
export const tools = [
  'run_desktop_task',
  'research_with_firecrawl',
  'inspect_screen',
  'recall_memory',
  'save_memory',
  'pause_or_stop_agent',
]
// Offered to Gemini sessions when the Claude Code agent is on. Hover checks
// the setting again when the tool is called.
export const agentTool = 'delegate_to_claude_code'
