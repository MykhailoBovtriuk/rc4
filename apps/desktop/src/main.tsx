import '@fontsource-variable/inter/wght.css';
import './styles.css';
import { render } from 'preact';
import { connect } from './api.ts';
import { Access } from './access/Access.tsx';
import { Onboarding } from './onboarding/Onboarding.tsx';
import { Settings } from './settings/Settings.tsx';

const api = await connect();
const root = document.getElementById('app');
if (root) {
  const view = location.hash.startsWith('#settings') ? <Settings api={api} /> : location.hash === '#access' ? <Access api={api} /> : <Onboarding api={api} />;
  render(view, root);
}
