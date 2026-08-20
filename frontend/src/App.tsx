import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import './App.css';

interface Campaign {
  id: string;
  name: string;
  difficulty: string;
  status: string;
}

function App() {
  const [healthStatus, setHealthStatus] = useState<string>('Checking...');
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const navigate = useNavigate();

  useEffect(() => {
    fetch('/api/health')
      .then(res => res.json())
      .then(data => setHealthStatus(data.status))
      .catch((err) => {
        console.error(err);
        setHealthStatus('Error connecting to backend');
      });
      
    fetch('/api/campaigns')
      .then(res => res.json())
      .then(data => {
        if (Array.isArray(data)) setCampaigns(data);
      })
      .catch(console.error);
  }, []);

  return (
    <div className="app-container">
      <header className="glass-header">
        <h1>PhishDrill Platform</h1>
        <p className="status">Backend Status: <span className={healthStatus === 'ok' ? 'ok' : 'error'}>{healthStatus}</span></p>
      </header>
      
      <main className="main-content">
        <section className="glass-panel analytics-panel">
          <h2>Dashboard</h2>
          <p>NIST Phish Scale Results and Interactions metrics</p>
          <div className="stats-grid">
            <div className="stat-card">
              <h3>Report Rate</h3>
              <span>--%</span>
            </div>
            <div className="stat-card">
              <h3>Click Rate</h3>
              <span>--%</span>
            </div>
            <div className="stat-card">
              <h3>Campaigns</h3>
              <span>{campaigns.length}</span>
            </div>
          </div>
          
          <div style={{ marginTop: '2rem' }}>
            <h3 style={{ borderBottom: '1px solid rgba(255,255,255,0.1)', paddingBottom: '0.5rem' }}>Recent Campaigns</h3>
            {campaigns.length === 0 ? <p style={{ opacity: 0.6 }}>No campaigns found.</p> : (
              <ul style={{ listStyle: 'none', padding: 0 }}>
                {campaigns.map(c => (
                  <li key={c.id} style={{ padding: '0.8rem 0', display: 'flex', justifyContent: 'space-between', borderBottom: '1px solid rgba(255,255,255,0.05)'}}>
                    <strong>{c.name}</strong>
                    <span style={{ fontSize: '0.9rem', color: '#38bdf8' }}>{c.difficulty.toUpperCase()} | {c.status}</span>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </section>
        
        <section className="glass-panel builder-panel">
          <h2>Campaign Designer</h2>
          <p>AI Email Assistant ready to help you craft NIST-compliant lures.</p>
          <button className="btn-primary" onClick={() => navigate('/campaigns/new')}>New Campaign</button>
        </section>
      </main>
    </div>
  );
}

export default App;
