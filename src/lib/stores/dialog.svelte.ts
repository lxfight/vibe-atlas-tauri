/**
 * 全局对话框 store + 函数式 API。
 * - text / password 输入
 * - confirm 确认对话框
 * - 可选复选框（用于"保存密码"等次选项）
 */
export type DialogType = 'text' | 'confirm';
export type InputType = 'text' | 'password';

export const dialog = $state({
  open: false,
  type: 'text' as DialogType,
  inputType: 'text' as InputType,
  title: '',
  message: '',
  defaultValue: '',
  confirmText: '确认',
  cancelText: '取消',
  showCheckbox: false,
  checkboxLabel: '',
  checkboxValue: false,
});

interface DialogResult {
  value: string | null;
  checked: boolean;
}
let resolver: ((r: DialogResult) => void) | null = null;

function reset() {
  dialog.inputType = 'text';
  dialog.showCheckbox = false;
  dialog.checkboxLabel = '';
  dialog.checkboxValue = false;
}

export function requestTextInput(opts: {
  title: string;
  message?: string;
  defaultValue?: string;
  confirmText?: string;
  cancelText?: string;
}): Promise<string | null> {
  return new Promise((resolve) => {
    reset();
    dialog.type = 'text';
    dialog.title = opts.title;
    dialog.message = opts.message ?? '';
    dialog.defaultValue = opts.defaultValue ?? '';
    dialog.confirmText = opts.confirmText ?? '确认';
    dialog.cancelText = opts.cancelText ?? '取消';
    dialog.open = true;
    resolver = (r) => resolve(r.value);
  });
}

export function requestConfirm(opts: {
  title: string;
  message?: string;
  confirmText?: string;
  cancelText?: string;
}): Promise<boolean> {
  return new Promise((resolve) => {
    reset();
    dialog.type = 'confirm';
    dialog.title = opts.title;
    dialog.message = opts.message ?? '';
    dialog.defaultValue = '';
    dialog.confirmText = opts.confirmText ?? '确认';
    dialog.cancelText = opts.cancelText ?? '取消';
    dialog.open = true;
    resolver = (r) => resolve(r.value !== null);
  });
}

export function requestPasswordInput(opts: {
  title: string;
  message?: string;
  allowSave?: boolean;
  saveLabel?: string;
  confirmText?: string;
}): Promise<{ password: string; save: boolean } | null> {
  return new Promise((resolve) => {
    reset();
    dialog.type = 'text';
    dialog.inputType = 'password';
    dialog.title = opts.title;
    dialog.message = opts.message ?? '';
    dialog.defaultValue = '';
    dialog.confirmText = opts.confirmText ?? '连接';
    dialog.cancelText = '取消';
    dialog.showCheckbox = !!opts.allowSave;
    dialog.checkboxLabel = opts.saveLabel ?? '保存密码到系统钥匙串';
    dialog.checkboxValue = false;
    dialog.open = true;
    resolver = (r) => {
      if (r.value === null) resolve(null);
      else resolve({ password: r.value, save: r.checked });
    };
  });
}

export function resolveDialog(value: string | null, checked = false) {
  const r = resolver;
  dialog.open = false;
  resolver = null;
  r?.({ value, checked });
}
