import { useI18n } from '../i18n';

export function LanguageToggle() {
  const { language, setLanguage, t } = useI18n();

  return (
    <div className="ground lang" role="group" aria-label={t.common.language}>
      <button type="button" aria-pressed={language === 'en'} onClick={() => setLanguage('en')}>
        EN
      </button>
      <button type="button" aria-pressed={language === 'zh'} onClick={() => setLanguage('zh')}>
        中文
      </button>
    </div>
  );
}
