import 'dotenv/config';
import { PrismaClient, AdminRole } from '@prisma/client';
import { PrismaPg } from '@prisma/adapter-pg';
import * as bcrypt from 'bcrypt';

const adapter = new PrismaPg({ connectionString: process.env.DATABASE_URL! });
const prisma = new PrismaClient({ adapter });

async function main() {
  const email = 'admin@ciacems.com';
  const password = 'admin123';
  
  // Hachage du mot de passe avec bcrypt (10 tours)
  const hashedPassword = await bcrypt.hash(password, 10);

  const admin = await prisma.admin.upsert({
    where: { email },
    update: {
      password: hashedPassword, // Met à jour le mot de passe au cas où on relance le script
    },
    create: {
      nom: 'Administrateur',
      prenoms: 'Super',
      numero: '0000000000',
      email: email,
      password: hashedPassword,
      role: AdminRole.SUPER_ADMIN,
    },
  });

  console.log(`✅ Admin prêt : ${admin.email}`);
  console.log(`✅ Mot de passe : ${password}`);
}

main()
  .catch((e) => {
    console.error(e);
    process.exit(1);
  })
  .finally(async () => {
    await prisma.$disconnect();
  });
