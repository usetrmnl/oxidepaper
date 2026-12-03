import hljs from 'highlight.js/lib/core';
import javascript from 'highlight.js/lib/languages/javascript';
import json from 'highlight.js/lib/languages/json';
import php from 'highlight.js/lib/languages/php';
import python from 'highlight.js/lib/languages/python';
import ruby from 'highlight.js/lib/languages/ruby';
import xml from 'highlight.js/lib/languages/xml';
import yaml from 'highlight.js/lib/languages/yaml';
import { useMemo } from 'react';
import liquid from '@/lib/liquid';
import type { TransformLanguage } from '@/types/screen';

hljs.registerLanguage('javascript', javascript);
hljs.registerLanguage('json', json);
hljs.registerLanguage('liquid', liquid);
hljs.registerLanguage('php', php);
hljs.registerLanguage('python', python);
hljs.registerLanguage('ruby', ruby);
hljs.registerLanguage('xml', xml);
hljs.registerLanguage('yaml', yaml);

type Language = TransformLanguage | 'json' | 'yaml' | 'liquid';

const grammars: Record<Language, string> = {
    json: 'json',
    yaml: 'yaml',
    liquid: 'liquid',
    node: 'javascript',
    php: 'php',
    python: 'python',
    ruby: 'ruby',
};

interface Props {
    code: string;
    language: Language;
    className?: string;
}

export default function HighlightedCode({ code, language, className = 'max-h-96' }: Props) {
    // highlight.js escapes the source, so its markup is safe to inject.
    const html = useMemo(() => hljs.highlight(code, { language: grammars[language] }).value, [code, language]);

    return (
        <pre className={`${className} overflow-auto rounded-md bg-zinc-100 font-mono text-xs dark:bg-zinc-800`}>
            <code
                className="hljs block bg-transparent! p-3 scheme-light dark:scheme-dark"
                dangerouslySetInnerHTML={{ __html: html }}
            />
        </pre>
    );
}
