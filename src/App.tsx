import { Route, Routes } from "react-router-dom";

import { AppShell } from "./components/layout/AppShell";
import { ButtonsPage } from "./pages/device/ButtonsPage";
import { LightingPage } from "./pages/device/LightingPage";
import { MacrosPage } from "./pages/device/MacrosPage";
import { OverviewPage } from "./pages/device/OverviewPage";
import { PerformancePage } from "./pages/device/PerformancePage";
import { PowerPage } from "./pages/device/PowerPage";
import { AutomationsPage } from "./pages/customization/AutomationsPage";
import { ProfilesPage } from "./pages/customization/ProfilesPage";
import { DiagnosticsPage } from "./pages/tools/DiagnosticsPage";
import { StatisticsPage } from "./pages/tools/StatisticsPage";
import { AboutPage } from "./pages/system/AboutPage";
import { SettingsPage } from "./pages/system/SettingsPage";
import { UpdatesPage } from "./pages/system/UpdatesPage";

export default function App() {
  return (
    <Routes>
      <Route element={<AppShell />}>
        <Route path="/" element={<OverviewPage />} />
        <Route path="/desempenho" element={<PerformancePage />} />
        <Route path="/botoes" element={<ButtonsPage />} />
        <Route path="/iluminacao" element={<LightingPage />} />
        <Route path="/macros" element={<MacrosPage />} />
        <Route path="/energia" element={<PowerPage />} />
        <Route path="/perfis" element={<ProfilesPage />} />
        <Route path="/automacoes" element={<AutomationsPage />} />
        <Route path="/diagnostico" element={<DiagnosticsPage />} />
        <Route path="/estatisticas" element={<StatisticsPage />} />
        <Route path="/configuracoes" element={<SettingsPage />} />
        <Route path="/atualizacoes" element={<UpdatesPage />} />
        <Route path="/sobre" element={<AboutPage />} />
      </Route>
    </Routes>
  );
}
