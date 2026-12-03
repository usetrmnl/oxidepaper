import type { HLJSApi, Language, Mode } from 'highlight.js';

const tags = [
    'if',
    'elsif',
    'else',
    'endif',
    'unless',
    'endunless',
    'case',
    'when',
    'endcase',
    'for',
    'endfor',
    'in',
    'break',
    'continue',
    'cycle',
    'tablerow',
    'endtablerow',
    'limit',
    'offset',
    'reversed',
    'assign',
    'capture',
    'endcapture',
    'increment',
    'decrement',
    'include',
    'render',
    'with',
    'as',
    'liquid',
    'echo',
    'template',
    'endtemplate',
    'and',
    'or',
    'contains',
];

/**
 * Liquid templates for highlight.js: the markup between Liquid delimiters is highlighted as HTML, which keeps its
 * state across them, so `{{ }}` inside an attribute value still reads as Liquid.
 */
export default function liquid(hljs: HLJSApi): Language {
    const filter: Mode = {
        begin: [/\|/, /\s*/, /[A-Za-z_][\w-]*/],
        beginScope: { 1: 'operator', 3: 'title.function' },
    };
    const expression: Mode[] = [
        hljs.QUOTE_STRING_MODE,
        hljs.APOS_STRING_MODE,
        hljs.C_NUMBER_MODE,
        filter,
        { scope: 'operator', match: /==|!=|<=|>=|<|>|\.\./ },
    ];
    const keywords = { keyword: tags, literal: ['true', 'false', 'nil', 'null', 'empty', 'blank'] };
    const delimited = (begin: RegExp, end: RegExp): Mode => ({
        begin,
        end,
        beginScope: 'template-tag',
        endScope: 'template-tag',
        keywords,
        contains: expression,
    });

    return {
        name: 'Liquid',
        aliases: ['liquid'],
        subLanguage: 'xml',
        contains: [
            hljs.COMMENT(/\{%-?\s*comment\s*-?%\}/, /\{%-?\s*endcomment\s*-?%\}/),
            hljs.COMMENT(/\{%-?\s*#/, /-?%\}/),
            {
                begin: /\{%-?\s*raw\s*-?%\}/,
                end: /\{%-?\s*endraw\s*-?%\}/,
                beginScope: 'template-tag',
                endScope: 'template-tag',
            },
            delimited(/\{%-?/, /-?%\}/),
            delimited(/\{\{-?/, /-?\}\}/),
        ],
    };
}
