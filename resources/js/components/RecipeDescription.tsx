import { Button } from '@fluxui-dev/react';
import DOMPurify from 'dompurify';
import { useLayoutEffect, useMemo, useRef, useState } from 'react';

DOMPurify.addHook('afterSanitizeAttributes', (node) => {
    if (node.tagName === 'A') {
        node.setAttribute('target', '_blank');
        node.setAttribute('rel', 'noopener noreferrer');
    }
});

const ALLOWED_TAGS = ['a', 'br', 'p', 'b', 'strong', 'i', 'em', 'u', 'code', 'ul', 'ol', 'li', 'span'];
const ALLOWED_ATTR = ['href', 'title'];

const sizes = {
    sm: 'text-xs text-zinc-400 dark:text-white/50',
    base: 'text-sm text-zinc-500 dark:text-white/70',
};

const clamps = {
    2: 'line-clamp-2',
    3: 'line-clamp-3',
};

interface Props {
    html: string;
    size?: keyof typeof sizes;
    lines?: keyof typeof clamps;
    expandable?: boolean;
    className?: string;
}

export default function RecipeDescription({
    html,
    size = 'base',
    lines = 3,
    expandable = true,
    className = '',
}: Props) {
    const safeHtml = useMemo(() => DOMPurify.sanitize(html, { ALLOWED_TAGS, ALLOWED_ATTR }), [html]);
    const ref = useRef<HTMLDivElement>(null);
    const [expanded, setExpanded] = useState(false);
    const [overflowing, setOverflowing] = useState(false);

    useLayoutEffect(() => {
        const element = ref.current;
        if (!element || !expandable || expanded) return;

        const measure = () => setOverflowing(element.scrollHeight > element.clientHeight + 1);
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        return () => observer.disconnect();
    }, [safeHtml, expandable, expanded]);

    return (
        <div className={className}>
            <div
                ref={ref}
                className={`${sizes[size]} [&_a]:text-zinc-800 [&_a]:underline [&_a]:underline-offset-2 dark:[&_a]:text-white [&_li]:ml-4 [&_ol]:list-decimal [&_p+p]:mt-2 [&_ul]:list-disc ${expanded ? '' : clamps[lines]}`}
                dangerouslySetInnerHTML={{ __html: safeHtml }}
            />
            {expandable && (overflowing || expanded) && (
                <Button variant="ghost" size="xs" inset="left" className="mt-1" onClick={() => setExpanded(!expanded)}>
                    {expanded ? 'Show less' : 'Show more'}
                </Button>
            )}
        </div>
    );
}
