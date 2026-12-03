import { Button } from '@fluxui-dev/react';
import { CheckIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';
import { useState } from 'react';

/** A shell command in a terminal-style block, with a button that copies it. */
export default function CopyableCommand({ children }: { children: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        await navigator.clipboard.writeText(children);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    };

    return (
        <div className="flex items-start gap-2 rounded-md bg-zinc-900 py-2 pr-2 pl-4 text-zinc-100">
            <pre className="min-w-0 flex-1 overflow-x-auto py-1 font-mono text-sm">{children}</pre>
            <Button
                size="sm"
                variant="ghost"
                icon={copied ? CheckIcon : ClipboardDocumentIcon}
                aria-label={copied ? 'Copied' : 'Copy command'}
                onClick={copy}
                className="text-zinc-300!"
            />
        </div>
    );
}
