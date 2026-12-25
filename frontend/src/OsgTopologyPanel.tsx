import { useEffect, useMemo, useState } from 'react';

// Ontological Soma Graph (OSG) topology view with a systemic query builder.
// 2D SVG rendering of macro-organ nodes and cross-organ coupling edges, plus a
// cascade query that highlights organs reached by a dysfunction originating in
// one organ. This is a 2D stand-in; the whole-body 3D renderer is still deferred.

interface OrganNode {
  uberon_id: string;
  name: string;
  system: string;
  functions: string[];
  biomarkers: string[];
}

interface CrossOrganCoupling {
  source_organ: string;
  target_organ: string;
  coupling_type: string;
  strength: number;
  mediators: string[];
  evidence_level: string;
  description: string;
}

interface OrganSystemGraph {
  nodes: Record<string, OrganNode>;
  edges: CrossOrganCoupling[];
}

interface OrganDysfunction {
  organ: string;
  dysfunction_type: string;
  severity: number;
  pathway: string[];
  mediators: string[];
}

interface DysfunctionCascade {
  initial_organ: string;
  initial_dysfunction: string;
  affected_organs: Record<string, OrganDysfunction>;
  total_risk_score: number;
}

const API_BASE = import.meta.env.VITE_API_URL || 'http://localhost:8080';
const WIDTH = 640;
const HEIGHT = 420;
const RADIUS = 160;

/** Deterministic circular layout so the same graph always renders the same way. */
function layoutNodes(ids: string[]): Record<string, { x: number; y: number }> {
  const out: Record<string, { x: number; y: number }> = {};
  const n = Math.max(ids.length, 1);
  ids.forEach((id, i) => {
    const angle = (2 * Math.PI * i) / n - Math.PI / 2;
    out[id] = { x: WIDTH / 2 + RADIUS * Math.cos(angle), y: HEIGHT / 2 + RADIUS * Math.sin(angle) };
  });
  return out;
}

/** Map severity in [0, 1] to a fill colour from pale to strong red. */
function severityColor(severity: number): string {
  const s = Math.max(0, Math.min(1, severity));
  const alpha = 0.15 + 0.85 * s;
  return `rgba(200, 40, 40, ${alpha.toFixed(3)})`;
}

function OsgTopologyPanel({ token }: { token: string }) {
  const [graph, setGraph] = useState<OrganSystemGraph | null>(null);
  const [origin, setOrigin] = useState('');
  const [dysfunction, setDysfunction] = useState('');
  const [severity, setSeverity] = useState('0.7');
  const [cascade, setCascade] = useState<DysfunctionCascade | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const authHeaders = () => ({
    Authorization: `Bearer ${token}`,
    'Content-Type': 'application/json',
  });

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const res = await fetch(`${API_BASE}/api/v1/organ-system-graph`, { headers: authHeaders() });
        if (!res.ok) throw new Error(await res.text());
        const data: OrganSystemGraph = await res.json();
        if (!cancelled) {
          setGraph(data);
          const first = Object.keys(data.nodes)[0];
          if (first) setOrigin(first);
        }
      } catch (e) {
        if (!cancelled) setError(e instanceof Error ? e.message : String(e));
      }
    })();
    return () => {
      cancelled = true;
    };
    // token is stable for the session; reload only when it changes
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  const positions = useMemo(() => layoutNodes(graph ? Object.keys(graph.nodes) : []), [graph]);

  const runCascade = async () => {
    const sev = Number(severity);
    if (!origin || !dysfunction.trim()) {
      setError('Choose an origin organ and describe the dysfunction.');
      return;
    }
    if (!(sev >= 0 && sev <= 1)) {
      setError('Severity must be between 0 and 1.');
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const res = await fetch(`${API_BASE}/api/v1/organ-system-graph/cascade`, {
        method: 'POST',
        headers: authHeaders(),
        body: JSON.stringify({
          initial_organ: origin,
          initial_dysfunction: dysfunction.trim(),
          severity: sev,
        }),
      });
      if (!res.ok) throw new Error(await res.text());
      setCascade(await res.json());
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  };

  const affected = cascade?.affected_organs ?? {};

  return (
    <section className="panel osg-topology-panel">
      <h2>Organ topology &amp; systemic query</h2>

      <div className="osg-query-builder">
        <label>
          Origin organ
          <select value={origin} onChange={(e) => setOrigin(e.target.value)} disabled={!graph}>
            {graph &&
              Object.values(graph.nodes).map((n) => (
                <option key={n.uberon_id} value={n.uberon_id}>
                  {n.name} ({n.uberon_id})
                </option>
              ))}
          </select>
        </label>
        <label>
          Dysfunction
          <input
            type="text"
            value={dysfunction}
            placeholder="e.g. insulin resistance"
            onChange={(e) => setDysfunction(e.target.value)}
          />
        </label>
        <label>
          Severity (0–1)
          <input type="number" min="0" max="1" step="0.05" value={severity} onChange={(e) => setSeverity(e.target.value)} />
        </label>
        <button onClick={runCascade} disabled={loading || !graph}>
          {loading ? 'Running…' : 'Run cascade'}
        </button>
      </div>

      {error && <p className="error">{error}</p>}

      {graph && (
        <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} width="100%" role="img" aria-label="Organ system topology">
          {graph.edges.map((e, i) => {
            const a = positions[e.source_organ];
            const b = positions[e.target_organ];
            if (!a || !b) return null;
            return (
              <line
                key={`${e.source_organ}-${e.target_organ}-${i}`}
                x1={a.x}
                y1={a.y}
                x2={b.x}
                y2={b.y}
                stroke="#6b7280"
                strokeWidth={1 + 3 * e.strength}
                strokeOpacity={0.6}
              >
                <title>{`${e.coupling_type}: ${e.description}`}</title>
              </line>
            );
          })}
          {Object.values(graph.nodes).map((n) => {
            const p = positions[n.uberon_id];
            const hit = affected[n.uberon_id];
            const isOrigin = cascade?.initial_organ === n.uberon_id;
            return (
              <g key={n.uberon_id}>
                <circle
                  cx={p.x}
                  cy={p.y}
                  r={isOrigin ? 22 : 18}
                  fill={hit ? severityColor(hit.severity) : '#e5e7eb'}
                  stroke={isOrigin ? '#111827' : '#9ca3af'}
                  strokeWidth={isOrigin ? 3 : 1}
                >
                  <title>{hit ? `${hit.dysfunction_type} (severity ${hit.severity.toFixed(2)})` : n.system}</title>
                </circle>
                <text x={p.x} y={p.y + 34} textAnchor="middle" fontSize="11" fill="#111827">
                  {n.name}
                </text>
              </g>
            );
          })}
        </svg>
      )}

      {cascade && (
        <div className="osg-cascade-result">
          <p>
            Total risk score: <strong>{cascade.total_risk_score.toFixed(3)}</strong> — {Object.keys(affected).length} organ(s) reached.
          </p>
          <ul>
            {Object.values(affected).map((o) => (
              <li key={o.organ}>
                {o.organ}: {o.dysfunction_type} (severity {o.severity.toFixed(2)}) via {o.pathway.join(' → ')}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

export default OsgTopologyPanel;
