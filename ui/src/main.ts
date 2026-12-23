import { createApp } from 'vue'
import { createPinia } from 'pinia'
import {
  Button,
  Checkbox,
  ConfigProgrammatic,
  Datepicker,
  Datetimepicker,
  Dialog,
  Dropdown,
  Field,
  Icon,
  Input,
  Loading,
  Message,
  Modal,
  Numberinput,
  Pagination,
  Select,
  Switch,
  Table,
  Tag,
  Timepicker,
  Toast,
  Upload,
} from 'buefy'
import 'buefy/dist/css/buefy.css'
import '@fortawesome/fontawesome-free/css/fontawesome.min.css'
import '@fortawesome/fontawesome-free/css/solid.min.css'
import '@fortawesome/fontawesome-free/css/regular.min.css'
import '@fortawesome/fontawesome-free/css/brands.min.css'
import './css/app.css'

import App from './App.vue'
import router from './router'

const app = createApp(App)

console.info(`🌾 PadiBase Studio v${__APP_VERSION__}`)

app.use(createPinia())
app.use(router)

ConfigProgrammatic.setOptions({
  defaultIconPack: 'fas',
})

;[
  Button,
  Checkbox,
  Datepicker,
  Datetimepicker,
  Dialog,
  Dropdown,
  Field,
  Icon,
  Input,
  Loading,
  Message,
  Modal,
  Numberinput,
  Pagination,
  Select,
  Switch,
  Table,
  Tag,
  Timepicker,
  Toast,
  Upload,
].forEach((plugin) => app.use(plugin))

app.mount('#app')
