import { useState, useEffect, useCallback } from 'react';
import { getConfig, saveConfig } from '../shared/storage';
import { ClueMindApi } from '../shared/api';

export default function App() {
  const [serverUrl, setServerUrl] = useState('');
  const [authToken, setAuthToken] = useState('');
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<{ ok: boolean; text: string } | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveResult, setSaveResult] = useState<{ ok: boolean; text: string } | null>(null);

  useEffect(() => {
    getConfig().then((c) => {
      setServerUrl(c.serverUrl);
      setAuthToken(c.authToken);
    });
  }, []);

  const handleTest = useCallback(async () => {
    setTesting(true);
    setTestResult(null);
    try {
      await saveConfig({ serverUrl, authToken });
      const version = await ClueMindApi.healthCheck();
      setTestResult({ ok: true, text: `Connected! Server v${version}` });
    } catch (err) {
      setTestResult({ ok: false, text: String(err) });
    } finally {
      setTesting(false);
    }
  }, [serverUrl, authToken]);

  const handleSave = useCallback(async () => {
    setSaving(true);
    setSaveResult(null);
    try {
      await saveConfig({ serverUrl, authToken });
      setSaveResult({ ok: true, text: 'Settings saved' });
    } catch (err) {
      setSaveResult({ ok: false, text: String(err) });
    } finally {
      setSaving(false);
    }
  }, [serverUrl, authToken]);

  return (
    <div className="max-w-md mx-auto p-6">
      <h1 className="text-xl font-bold text-gray-900 mb-6">ClueMind Settings</h1>

      <div className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-gray-700 mb-1">Server URL</label>
          <input
            type="text"
            value={serverUrl}
            onChange={(e) => setServerUrl(e.target.value)}
            placeholder="http://localhost:3817"
            className="w-full px-3 py-2 text-sm border border-gray-300 rounded-lg focus:ring-1 focus:ring-blue-500 focus:border-blue-500"
          />
        </div>

        <div>
          <label className="block text-sm font-medium text-gray-700 mb-1">Auth Token</label>
          <input
            type="password"
            value={authToken}
            onChange={(e) => setAuthToken(e.target.value)}
            placeholder="Enter server auth token"
            className="w-full px-3 py-2 text-sm border border-gray-300 rounded-lg focus:ring-1 focus:ring-blue-500 focus:border-blue-500"
          />
        </div>

        <div className="flex items-center gap-3 pt-2">
          <button
            onClick={handleTest}
            disabled={testing || !serverUrl || !authToken}
            className="px-4 py-2 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {testing ? 'Testing...' : 'Test Connection'}
          </button>
          <button
            onClick={handleSave}
            disabled={saving}
            className="px-4 py-2 text-sm bg-gray-100 text-gray-700 rounded-lg hover:bg-gray-200 disabled:opacity-50"
          >
            {saving ? 'Saving...' : 'Save'}
          </button>
        </div>

        {testResult && (
          <p className={`text-sm ${testResult.ok ? 'text-green-600' : 'text-red-600'}`}>
            {testResult.text}
          </p>
        )}
        {saveResult && (
          <p className={`text-sm ${saveResult.ok ? 'text-green-600' : 'text-red-600'}`}>
            {saveResult.text}
          </p>
        )}
      </div>
    </div>
  );
}
