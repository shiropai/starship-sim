import { createRoot } from 'react-dom/client';
import { EngineView } from './EngineView';

const root = document.getElementById('root');
if (!root) throw new Error('#root is missing');
createRoot(root).render(<EngineView />);
