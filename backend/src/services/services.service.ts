import { Injectable } from '@nestjs/common';
import { CreateServiceDto } from './dto/create-service.dto';
import { UpdateServiceDto } from './dto/update-service.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class ServicesService {
  constructor(private readonly prisma: PrismaService) {}

  create(createServiceDto: CreateServiceDto) {
    const { tagIds, ...data } = createServiceDto;
    return this.prisma.service.create({
      data: {
        ...data,
        tags: tagIds ? {
          create: tagIds.map(id => ({
            tag: { connect: { id } }
          }))
        } : undefined,
      },
      include: { tags: { include: { tag: true } } },
    });
  }

  findAll() {
    return this.prisma.service.findMany({
      include: { tags: { include: { tag: true } } },
    });
  }

  findOne(id: number) {
    return this.prisma.service.findUnique({
      where: { id },
      include: { tags: { include: { tag: true } } },
    });
  }

  update(id: number, updateServiceDto: UpdateServiceDto) {
    const { tagIds, ...data } = updateServiceDto;
    return this.prisma.service.update({
      where: { id },
      data: {
        ...data,
        tags: tagIds ? {
          deleteMany: {},
          create: tagIds.map(tagId => ({
            tag: { connect: { id: tagId } }
          }))
        } : undefined,
      },
      include: { tags: { include: { tag: true } } },
    });
  }

  remove(id: number) {
    return this.prisma.service.delete({
      where: { id },
    });
  }
}
