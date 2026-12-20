import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { AppLock } from "./app/AppLock";
import { AppShell } from "./app/AppShell";
import { ChatPinProvider } from "./app/ChatPinContext";
import { InflightProvider } from "./app/InflightContext";
import { LayoutChromeProvider } from "./app/LayoutChromeContext";
import { PrefsProvider } from "./app/PrefsContext";
import { RequireProvider } from "./app/RequireProvider";
import { ChatPage } from "./pages/chat/ChatPage";
import { ModelsPage } from "./pages/models/ModelsPage";
import { OnboardingPage } from "./pages/onboarding/OnboardingPage";
import { PromptsPage } from "./pages/prompts/PromptsPage";
import { SettingsPage } from "./pages/settings/SettingsPage";
import "./styles/app.css";

export default function App() {
  return (
    <PrefsProvider>
      <LayoutChromeProvider>
        <AppLock>
          <InflightProvider>
            <ChatPinProvider>
              <BrowserRouter>
                <Routes>
                  <Route element={<AppShell />}>
                    <Route
                      index
                      element={
                        <RequireProvider>
                          <ChatPage />
                        </RequireProvider>
                      }
                    />
                    <Route path="onboarding" element={<OnboardingPage />} />
                    <Route path="models" element={<ModelsPage />} />
                    <Route path="prompts" element={<PromptsPage />} />
                    <Route path="settings" element={<SettingsPage />} />
                    <Route path="*" element={<Navigate to="/" replace />} />
                  </Route>
                </Routes>
              </BrowserRouter>
            </ChatPinProvider>
          </InflightProvider>
        </AppLock>
      </LayoutChromeProvider>
    </PrefsProvider>
  );
}
