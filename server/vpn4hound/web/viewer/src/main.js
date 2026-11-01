import { createApp } from 'vue';
import { createVuetify } from 'vuetify';
import { VApp, VAppBar, VMain, VNavigationDrawer, VSnackbar, VBtn, VBtnToggle, VChip, VCard, VCardText, VCardActions, VDialog, VSelect, VTextField, VTextarea,
  VSwitch, VSlider, VDataTableServer, VMenu, VList, VListItem, VCheckboxBtn, VAlert, VTabs, VTab, VExpansionPanels, VExpansionPanel, VIcon, VProgressLinear, VSpacer } from 'vuetify/components';
import { aliases, mdi } from 'vuetify/iconsets/mdi-svg';
import 'vuetify/styles';
import './app.css';
import App from './App.vue';

const vuetify = createVuetify({
  components: { VApp, VAppBar, VMain, VNavigationDrawer, VSnackbar, VBtn, VBtnToggle, VChip, VCard, VCardText, VCardActions, VDialog, VSelect, VTextField, VTextarea,
    VSwitch, VSlider, VDataTableServer, VMenu, VList, VListItem, VCheckboxBtn, VAlert, VTabs, VTab, VExpansionPanels, VExpansionPanel, VIcon, VProgressLinear, VSpacer },
  icons: { defaultSet: 'mdi', aliases, sets: {mdi} },
  theme: {defaultTheme: 'v4hDark', cspNonce: document.querySelector('meta[name="csp-nonce"]')?.content,
    themes: {v4hDark: {dark: true, colors: {background: '#0a0f16', surface: '#111a25', 'surface-variant': '#1a2634', primary: '#6cb2ff', secondary: '#19c9b2', info: '#78baf0', error: '#ff9d92', warning: '#f0c070', success: '#7ddba0'}}}},
  defaults: {VBtn: {rounded: 'lg', variant: 'tonal', size: 'small'}, VTextField: {variant: 'outlined', density: 'compact', hideDetails: 'auto'},
    VTextarea: {variant: 'outlined', density: 'compact', hideDetails: 'auto'}, VSelect: {variant: 'outlined', density: 'compact', hideDetails: 'auto'}},
});
createApp(App).use(vuetify).mount('#app');
