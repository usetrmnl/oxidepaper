import { Button } from '@fluxui-dev/react';
import { CodeBracketIcon } from '@heroicons/react/24/outline';
import { useState } from 'react';
import HighlightedCode from '@/components/HighlightedCode';
import type { RecipeFile } from '@/types/screen';

/** A recipe's source files, one at a time, opening on its first template. */
export default function RecipeSource({ files }: { files: RecipeFile[] }) {
    const [fileName, setFileName] = useState(
        () => files.find((file) => file.name !== 'settings.yml')?.name ?? files[0]?.name,
    );
    const file = files.find((candidate) => candidate.name === fileName);

    return (
        <div className="flex min-h-0 flex-1 flex-col gap-3 md:flex-row">
            <nav aria-label="Recipe files" className="flex shrink-0 flex-row flex-wrap gap-1 md:w-48 md:flex-col">
                {files.map((candidate) => (
                    <Button
                        key={candidate.name}
                        size="sm"
                        align="start"
                        icon={CodeBracketIcon}
                        variant={candidate.name === fileName ? 'filled' : 'ghost'}
                        aria-current={candidate.name === fileName}
                        onClick={() => setFileName(candidate.name)}
                    >
                        {candidate.name}
                    </Button>
                ))}
            </nav>
            {file && (
                <HighlightedCode key={file.name} code={file.code} language={file.language} className="min-h-0 flex-1" />
            )}
        </div>
    );
}
