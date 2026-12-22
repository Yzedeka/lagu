import { useRoute } from '@/lib/useRoute'
import { Nav } from '@/components/Nav'
import { Hero } from '@/components/Hero'
import { Showcase } from '@/components/Showcase'
import { Features } from '@/components/Features'
import { Shortcuts } from '@/components/Shortcuts'
import { DownloadCta } from '@/components/DownloadCta'
import { Faq } from '@/components/Faq'
import { Footer } from '@/components/Footer'
import { Docs } from '@/components/Docs'
import { DownloadsPage } from '@/components/Downloads'

export function App() {
  const route = useRoute()

  return (
    <div className="page">
      <Nav />
      <main>
        {route.name === 'home' && (
          <>
            <Hero />
            <Showcase />
            <Features />
            <Shortcuts />
            <DownloadCta />
            <Faq />
          </>
        )}
        {(route.name === 'download' || route.name === 'linux') && <DownloadsPage />}
        {route.name === 'docs' && <Docs slug={route.param} />}
      </main>
      <Footer />
    </div>
  )
}
