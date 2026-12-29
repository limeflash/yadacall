import { setupAppWindow } from './app-window';
import { setupCats } from './cats';
import { setupKeyboard, type Dictation } from './keyboard';
import { setupModes } from './modes';
import { setupReveal } from './reveal';
import { setupRoom } from './room';
import { setupSpeech } from './speech';
import { setupStory, type StoryText } from './story';
import { setupCopyButtons, setupDownloads } from '../downloads';

const data = JSON.parse(document.getElementById('landing-data')!.textContent!) as StoryText & { dictations: Dictation[] };

const frames = [setupReveal(), setupCats(), setupKeyboard(data.dictations), setupSpeech(), setupStory(data), setupAppWindow(), setupRoom()];
setupModes();
setupCopyButtons();
setupDownloads();

requestAnimationFrame(function frame(now) {
  frames.forEach((draw) => draw(now));
  requestAnimationFrame(frame);
});
