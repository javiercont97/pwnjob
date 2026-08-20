import { useState, useRef, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';

interface ChatMessage {
  role: 'user' | 'assistant';
  content: string;
}

export default function NewCampaign() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [input, setInput] = useState('');
  const [loading, setLoading] = useState(false);
  const [latestHtml, setLatestHtml] = useState('');
  const [latestEval, setLatestEval] = useState<any>(null);
  const [campaignName, setCampaignName] = useState('New Campaign');
  
  const chatEndRef = useRef<HTMLDivElement>(null);
  const navigate = useNavigate();

  useEffect(() => {
    chatEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  const handleSend = async () => {
    if (!input.trim()) return;
    const newMessages = [...messages, { role: 'user', content: input }];
    setMessages(newMessages as ChatMessage[]);
    setInput('');
    setLoading(true);

    try {
      const res = await fetch('/api/campaigns/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ messages: newMessages })
      });
      const data = await res.json();
      if (data.content) {
        const aiMsg = data.content;
        setMessages([...newMessages, { role: 'assistant', content: aiMsg }] as ChatMessage[]);
        
        const htmlMatch = aiMsg.match(/```html\n([\s\S]*?)```/);
        if (htmlMatch) setLatestHtml(htmlMatch[1].trim());

        const jsonMatch = aiMsg.match(/```json\n([\s\S]*?)```/);
        if (jsonMatch) {
          try {
            setLatestEval(JSON.parse(jsonMatch[1]));
          } catch(e) {}
        }
      } else {
        alert(data.error || "Unknown Error");
      }
    } catch (e) {
      alert("Failed to connect to AI");
    }
    setLoading(false);
  };

  const handleLaunch = async () => {
    setLoading(true);
    try {
      const difficulty = latestEval ? latestEval.difficulty : 'moderate';
      const res = await fetch('/api/campaigns', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name: campaignName,
          difficulty: difficulty.toString().toLowerCase(),
          template_html: latestHtml,
          targets: ['test@example.com']
        })
      });
      const data = await res.json();
      
      await fetch(`/api/campaigns/${data.id}/launch`, { method: 'POST' });
      alert("Campaign Dispatched Successfuly!");
      navigate('/');
    } catch (e) {
      alert("Failed to launch");
    }
    setLoading(false);
  };

  const renderMessageContent = (content: string) => {
    let clean = content.replace(/```html\n([\s\S]*?)```/g, '[Template Updated]');
    clean = clean.replace(/```json\n([\s\S]*?)```/g, '[NIST Evaluation Provided]');
    return clean;
  };

  return (
    <div className="app-container">
      <header className="glass-header">
        <h1>Create NIST Phishing Campaign</h1>
        <button onClick={() => navigate('/')} className="btn-secondary">Dashboard</button>
      </header>
      
      <div style={{ marginBottom: '1rem' }}>
        <input 
          value={campaignName} 
          onChange={e => setCampaignName(e.target.value)} 
          style={{ padding: "0.5rem", borderRadius: "8px", border: "1px solid rgba(255,255,255,0.2)", background: "rgba(0,0,0,0.3)", color: "white", width: "300px" }}
        />
      </div>

      <main className="main-content" style={{ gridTemplateColumns: '1.2fr 1fr' }}>
        <section className="glass-panel" style={{ display: 'flex', flexDirection: 'column', height: '600px', padding: '1.5rem' }}>
          <h2 style={{ fontSize: '1.2rem', marginBottom: '1rem' }}>AI Designer Chat</h2>
          <div style={{ flex: 1, overflowY: 'auto', marginBottom: '1rem', display: 'flex', flexDirection: 'column', gap: '0.8rem' }}>
            {messages.length === 0 && <p style={{ opacity: 0.6, fontSize: '0.9rem' }}>Tell the AI what kind of campaign you want to build (e.g. "Create a spoofed HR email about a new dress code").</p>}
            {messages.map((msg, i) => (
              <div key={i} style={{ 
                alignSelf: msg.role === 'user' ? 'flex-end' : 'flex-start',
                background: msg.role === 'user' ? 'var(--accent)' : 'rgba(255,255,255,0.1)',
                padding: '0.8rem 1rem',
                borderRadius: '12px',
                maxWidth: '90%',
                fontSize: '0.95rem'
              }}>
                <strong>{msg.role === 'user' ? 'You: ' : 'AI: '}</strong>
                <span>{renderMessageContent(msg.content)}</span>
              </div>
            ))}
            <div ref={chatEndRef} />
          </div>
          <div style={{ display: 'flex', gap: '0.5rem' }}>
            <input 
              value={input} 
              onChange={e => setInput(e.target.value)} 
              onKeyDown={e => e.key === 'Enter' ? handleSend() : null}
              placeholder="Refine template..." 
              style={{ flex: 1, padding: "0.75rem", borderRadius: "8px", border: "1px solid rgba(255,255,255,0.2)", background: "rgba(0,0,0,0.3)", color: "white" }}
            />
            <button className="btn-primary" onClick={handleSend} disabled={loading || !input} style={{ marginTop: 0 }}>
              {loading ? '...' : 'Send'}
            </button>
          </div>
        </section>

        <section className="glass-panel" style={{ display: 'flex', flexDirection: 'column', height: '600px', padding: '1.5rem' }}>
          <h2>Generated Lure Preview</h2>
          {latestEval && (
            <div style={{ background: 'rgba(0,0,0,0.4)', padding: '1rem', borderRadius: '8px', marginBottom: '1rem', border: '1px solid var(--accent)' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <span style={{ fontWeight: 600 }}>NIST Difficulty:</span>
                <span style={{ color: latestEval.difficulty === 'High' ? '#ef4444' : latestEval.difficulty === 'Moderate' ? '#f59e0b' : '#10b981', fontWeight: 'bold' }}>{latestEval.difficulty}</span>
              </div>
              <p style={{ margin: '0.5rem 0 0 0', fontSize: '0.85rem', opacity: 0.8 }}>{latestEval.reasoning}</p>
            </div>
          )}
          
          {latestHtml ? (
            <>
              <div 
                dangerouslySetInnerHTML={{ __html: latestHtml }} 
                style={{ background: '#fff', color: '#000', padding: '1rem', borderRadius: '4px', border: '1px solid #ccc', flex: 1, overflowY: 'auto' }} 
              />
              <button 
                className="btn-primary" 
                onClick={handleLaunch} 
                disabled={loading} 
                style={{ marginTop: '1rem', width: '100%', background: '#10b981' }}
              >
                {loading ? 'Launching...' : 'Deploy Campaign (Mailpit)'}
              </button>
            </>
          ) : (
            <p style={{ opacity: 0.6 }}>Your LLM-crafted HTML email will appear here for review.</p>
          )}
        </section>
      </main>
    </div>
  );
}
