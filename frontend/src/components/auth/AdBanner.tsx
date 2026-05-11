export default function AdBanner() {
  return (
    <div className="hidden md:flex flex-col items-center justify-center bg-gradient-to-br from-primary-500 to-primary-800 text-white p-12 rounded-l-2xl min-h-[480px]">
      <div className="text-4xl font-bold mb-4">CloudNote</div>
      <p className="text-lg text-primary-100 text-center max-w-xs">
        简洁高效的云笔记，让你的想法随时随地触手可及
      </p>
      <div className="mt-8 w-48 h-48 rounded-full bg-primary-400/30 flex items-center justify-center">
        <svg className="w-24 h-24 text-white/80" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 6.042A8.967 8.967 0 006 3.75c-1.052 0-2.062.18-3 .512v14.25A8.987 8.987 0 016 18c2.305 0 4.408.867 6 2.292m0-14.25a8.966 8.966 0 016-2.292c1.052 0 2.062.18 3 .512v14.25A8.987 8.987 0 0018 18a8.967 8.967 0 00-6 2.292m0-14.25v14.25" />
        </svg>
      </div>
    </div>
  );
}
