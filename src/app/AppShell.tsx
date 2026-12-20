import { NavLink, Outlet, useLocation } from "react-router-dom";
import { usePrefs } from "./PrefsContext";
import { useChatPinHandlers } from "./ChatPinContext";
import { useLayoutChrome } from "./LayoutChromeContext";
import { useCloseGuard } from "./useCloseGuard";
import { useAppHotkeys } from "./useAppHotkeys";
import { AppMenubar } from "./AppMenubar";

export function AppShell() {
  const { messages: m } = usePrefs();
  const pin = useChatPinHandlers();
  const layout = useLayoutChrome();
  const loc = useLocation();
  const onChat = loc.pathname === "/" || loc.pathname === "";
  useCloseGuard();
  useAppHotkeys();

  return (
    <div className="app">
      <AppMenubar />

      <div className="pinbar">
        <button
          type="button"
          className="pin"
          onClick={layout.toggleNav}
          title={
            layout.navCollapsed ? m.layout.expandNav : m.layout.collapseNav
          }
        >
          {layout.navCollapsed ? m.layout.expandNav : m.layout.collapseNav}
        </button>
        {onChat ? (
          <>
            <button
              type="button"
              className="pin"
              onClick={layout.toggleList}
              title={
                layout.listCollapsed
                  ? m.layout.expandList
                  : m.layout.collapseList
              }
            >
              {layout.listCollapsed
                ? m.layout.expandList
                : m.layout.collapseList}
            </button>
            <button
              type="button"
              className="pin"
              onClick={layout.toggleInspector}
              title={
                layout.inspectorCollapsed
                  ? m.layout.expandInspector
                  : m.layout.collapseInspector
              }
            >
              {layout.inspectorCollapsed
                ? m.layout.expandInspector
                : m.layout.collapseInspector}
            </button>
            <button
              type="button"
              className={`pin${layout.focusChat ? " primary" : ""}`}
              onClick={() =>
                layout.focusChat
                  ? layout.exitFocusChat()
                  : layout.enterFocusChat()
              }
              title={
                layout.focusChat ? m.layout.exitFocus : m.layout.enterFocus
              }
            >
              {layout.focusChat ? m.layout.exitFocus : m.layout.enterFocus}
            </button>
          </>
        ) : null}
        <span className="spacer" />
        <button
          type="button"
          className="pin primary"
          onClick={() => pin?.newChat()}
          disabled={!pin}
        >
          ＋ {m.pin.newChat}
        </button>
        <button
          type="button"
          className="pin"
          onClick={() => pin?.stopAll()}
          disabled={!pin?.canStop}
        >
          {m.pin.stop}
        </button>
        <button
          type="button"
          className="pin"
          onClick={() => pin?.exportMd()}
          disabled={!pin?.canExport}
        >
          {m.pin.exportMd}
        </button>
        <span className="spacer" />
        <LangPin />
      </div>

      <div
        className={`workspace no-shell-inspector${layout.navCollapsed ? " nav-collapsed" : ""}`}
      >
        <aside className="sidebar" aria-hidden={layout.navCollapsed}>
          {!layout.navCollapsed ? (
            <>
              <div className="sidebar-section">
                <div className="sidebar-label">{m.nav.chat}</div>
                <NavLink className={navClass} to="/" end>
                  {m.nav.allChats}
                </NavLink>
              </div>
              <div className="sidebar-section">
                <div className="sidebar-label">{m.nav.promptsSection}</div>
                <NavLink className={navClass} to="/prompts">
                  {m.nav.prompts}
                </NavLink>
                <NavLink className={navClass} to="/prompts?tab=characters">
                  {m.nav.characters}
                </NavLink>
              </div>
              <div className="sidebar-section">
                <div className="sidebar-label">{m.nav.modelsSection}</div>
                <NavLink className={navClass} to="/models">
                  {m.nav.models}
                </NavLink>
                <span className="nav-item later" aria-disabled="true">
                  {m.nav.plugins}
                  <span className="badge">{m.nav.later}</span>
                </span>
              </div>
              <div className="sidebar-section">
                <div className="sidebar-label">{m.nav.settingsSection}</div>
                <NavLink className={navClass} to="/settings">
                  {m.nav.settings}
                </NavLink>
                <NavLink className={navClass} to="/onboarding">
                  {m.pages.onboardingTitle}
                </NavLink>
                <span className="nav-item later" aria-disabled="true">
                  {m.nav.team}
                  <span className="badge">{m.nav.roadmap}</span>
                </span>
              </div>
            </>
          ) : (
            <button
              type="button"
              className="sidebar-rail-btn"
              onClick={layout.toggleNav}
              title={m.layout.expandNav}
            >
              »»
            </button>
          )}
        </aside>
        <main className="main main-fill">
          <Outlet />
        </main>
      </div>
    </div>
  );
}

function LangPin() {
  const { messages: m, toggleLocale } = usePrefs();
  return (
    <button type="button" className="pin" onClick={toggleLocale}>
      {m.pin.lang}
    </button>
  );
}

function navClass({ isActive }: { isActive: boolean }) {
  return isActive ? "nav-item active" : "nav-item";
}
