import { useState, useCallback } from 'react';
import { ConnectionStatus } from './components/ConnectionStatus';
import { QuickInput } from './components/QuickInput';
import { RecentDrops } from './components/RecentDrops';

export default function App() {
  const [refreshKey, setRefreshKey] = useState(0);
  const handleCreated = useCallback(() => setRefreshKey((k) => k + 1), []);

  return (
    <div className="w-80 p-3 space-y-3">
      <div className="flex items-center justify-between">
        <h1 className="text-base font-bold text-gray-900">ClueMind</h1>
        <ConnectionStatus />
      </div>

      <QuickInput onCreated={handleCreated} />

      <div className="border-t border-gray-100 pt-2">
        <RecentDrops refreshKey={refreshKey} />
      </div>
    </div>
  );
}
